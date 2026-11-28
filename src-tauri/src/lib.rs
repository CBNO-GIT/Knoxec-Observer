mod library;

use library::{new_id, Hit, Item, Library, Summary};
use scribe_core::{
    ask, audio, denoise, diarize, docs, docx, download, exam, formats, guide, hardware, ics, integrations, live, manifest::{self, Manifest}, markdown, profile, notes::{self, Notes, NotesOptions, OwnNote}, ollama, pdf, srs,
    share, templates::{self, Template}, transcribe, vault::Vault,
    Error, Result,
};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tauri::{AppHandle, Emitter, Manager, State};

/// Pas hier de naam aan als jullie app een eigen naam krijgt.
const APP_NAME: &str = "Observer";
/// Vaste naamsvermelding. Bewust geen instelling: gebruikers kunnen dit niet wijzigen.
const APP_AUTHOR: &str = "Ilias Belkhou";
const APP_COPYRIGHT: &str = "© 2026 Ilias Belkhou";
const KEYCHAIN_SERVICE: &str = "observer";
/// Vervang `assets/logo.png` door jullie logo; het komt in de PDF's.
const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");

struct AppState {
    data_dir: PathBuf,
    manifest: Manifest,
    library: Library,
    live: Mutex<Option<LiveRun>>,
    /// Stopknop van het delen dat nu loopt.
    sharing: Mutex<Option<Arc<std::sync::atomic::AtomicBool>>>,
}

struct LiveRun {
    session: live::LiveSession,
    title: String,
    device_name: String,
    subject: String,
    own_notes: Vec<OwnNote>,
    /// Sprekerherkenning: None = uit, Some(0) = automatisch, Some(n) = n sprekers.
    speakers: Option<u8>,
}

type St<'a> = State<'a, Arc<AppState>>;

impl AppState {
    fn models_dir(&self) -> PathBuf {
        self.data_dir.join("models")
    }
    fn downloads_dir(&self) -> PathBuf {
        self.data_dir.join("downloads")
    }
}

#[derive(Serialize, Clone)]
struct DownloadEvent {
    kind: &'static str,
    id: String,
    downloaded: u64,
    total: u64,
    status: String,
}

#[derive(Serialize, Clone)]
struct StageEvent {
    stage: String,
    done: usize,
    total: usize,
}

#[derive(Serialize)]
struct ModelStatus<T: Serialize> {
    #[serde(flatten)]
    model: T,
    installed: bool,
}

#[derive(Serialize)]
struct InstallerInfo {
    file: String,
    approx_gb: f64,
}

#[derive(Serialize)]
struct SetupState {
    platform: &'static str,
    system: hardware::SystemInfo,
    recommendation: hardware::Recommendation,
    whisper: Vec<ModelStatus<manifest::WhisperModel>>,
    llm: Vec<ModelStatus<manifest::LlmModel>>,
    ollama: ollama::Status,
    ollama_installer: Option<InstallerInfo>,
    library_encrypted: bool,
    app_name: &'static str,
}

fn platform_installer(m: &Manifest) -> Option<&manifest::Installer> {
    if cfg!(target_os = "windows") {
        Some(&m.ollama_installers.windows)
    } else if cfg!(target_os = "macos") {
        Some(&m.ollama_installers.macos)
    } else {
        None
    }
}

#[tauri::command]
async fn get_setup_state(state: St<'_>) -> Result<SetupState> {
    let m = &state.manifest;
    let system = hardware::system_info(&state.data_dir);
    let recommendation = hardware::recommend(&system, m);
    let oc = ollama::client()?;
    let ollama_status = ollama::status(&oc, ollama::DEFAULT_BASE).await;
    let whisper = m
        .whisper_models
        .iter()
        .map(|w| {
            // Snelle controle op grootte; de controlesom is al gecheckt bij het downloaden.
            let installed = std::fs::metadata(state.models_dir().join(&w.file)).map(|f| f.len() == w.bytes).unwrap_or(false);
            ModelStatus { model: w.clone(), installed }
        })
        .collect();
    let llm = m
        .llm_models
        .iter()
        .map(|l| ModelStatus { model: l.clone(), installed: ollama::has_model(&ollama_status.models, &l.ollama_tag) })
        .collect();
    Ok(SetupState {
        platform: std::env::consts::OS,
        system,
        recommendation,
        whisper,
        llm,
        ollama: ollama_status,
        ollama_installer: platform_installer(m).map(|i| InstallerInfo { file: i.file.clone(), approx_gb: i.approx_gb }),
        library_encrypted: state.library.persistent(),
        app_name: APP_NAME,
    })
}

#[tauri::command]
async fn download_whisper(app: AppHandle, state: St<'_>, id: String) -> Result<()> {
    let m = state.manifest.whisper(&id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let dest = state.models_dir().join(&m.file);
    let client = download::http_client()?;
    let id2 = id.clone();
    download::download_file(&client, &m.url, &dest, Some(&m.sha256), &state.manifest.allowed_hosts, move |p| {
        let _ = app.emit(
            "download",
            DownloadEvent { kind: "whisper", id: id2.clone(), downloaded: p.downloaded, total: p.total, status: "downloaden".into() },
        );
    })
    .await
}

#[tauri::command]
async fn install_ollama(app: AppHandle, state: St<'_>) -> Result<()> {
    let inst = platform_installer(&state.manifest)
        .ok_or_else(|| Error::Msg("Automatisch installeren wordt hier niet ondersteund. Installeer Ollama via https://ollama.com/download".into()))?
        .clone();
    // In het Store-pakket (MSIX) komt de installer in de map Downloads van de gebruiker. Die valt
    // buiten het pakket, zodat Ollama gewoon voor heel Windows geïnstalleerd wordt en niet in de
    // afgeschermde map van Observer terechtkomt.
    let dest = if is_packaged() {
        app.path().download_dir().map_err(|e| Error::Msg(e.to_string()))?.join(&inst.file)
    } else {
        state.downloads_dir().join(&inst.file)
    };
    let client = download::http_client()?;
    let app2 = app.clone();
    // Geen vaste controlesom: Ollama publiceert alleen "de nieuwste versie". Het bestand komt
    // via HTTPS van ollama.com; Windows controleert bovendien de handtekening bij het uitvoeren.
    download::download_file(&client, &inst.url, &dest, None, &state.manifest.allowed_hosts, move |p| {
        let _ = app2.emit(
            "download",
            DownloadEvent { kind: "ollama", id: "installer".into(), downloaded: p.downloaded, total: p.total, status: "downloaden".into() },
        );
    })
    .await?;
    let home = app.path().home_dir().map_err(|e| Error::Msg(e.to_string()))?;
    launch_installer(&dest, &home)
}

#[cfg(target_os = "windows")]
fn launch_installer(path: &Path, _home: &Path) -> Result<()> {
    // Normale installer met venster: de gebruiker klikt er zelf doorheen.
    if is_packaged() {
        // Via Verkenner, zodat de installer buiten het Store-pakket draait.
        std::process::Command::new("explorer.exe").arg(path).spawn()?;
    } else {
        std::process::Command::new(path).spawn()?;
    }
    Ok(())
}

/// Draait Observer als MSIX-pakket (Microsoft Store)? Dan draait alles wat Observer zelf start in
/// hetzelfde pakket mee, en zijn schrijfacties in AppData afgeschermd. Zie install_ollama,
/// start_ollama en mcp_info.
#[cfg(target_os = "windows")]
fn is_packaged() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentPackageFullName(length: *mut u32, name: *mut u16) -> i32;
    }
    const APPMODEL_ERROR_NO_PACKAGE: i32 = 15700;
    let mut len = 0u32;
    // Zonder buffer antwoordt Windows "buffer te klein" als er een pakket is, anders NO_PACKAGE.
    unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) != APPMODEL_ERROR_NO_PACKAGE }
}

#[cfg(not(target_os = "windows"))]
fn is_packaged() -> bool {
    false
}

#[cfg(target_os = "macos")]
fn launch_installer(path: &Path, home: &Path) -> Result<()> {
    let apps = home.join("Applications");
    std::fs::create_dir_all(&apps)?;
    let ok = std::process::Command::new("ditto").arg("-x").arg("-k").arg(path).arg(&apps).status()?.success();
    if !ok {
        return Err(Error::Msg("Uitpakken van Ollama mislukt.".into()));
    }
    std::process::Command::new("open").arg(apps.join("Ollama.app")).spawn()?;
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn launch_installer(_path: &Path, _home: &Path) -> Result<()> {
    Err(Error::Msg("Installeer Ollama via https://ollama.com/download".into()))
}

/// Probeert een geïnstalleerde Ollama te starten. Best effort.
#[tauri::command]
async fn start_ollama() -> Result<()> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    {
        Command::new("open").args(["-a", "Ollama"]).spawn()?;
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let exe = Path::new(&local).join("Programs").join("Ollama").join("ollama app.exe");
            if exe.exists() {
                if is_packaged() {
                    // Via Verkenner, zodat Ollama buiten het Store-pakket draait.
                    Command::new("explorer.exe").arg(&exe).spawn()?;
                } else {
                    Command::new(exe).creation_flags(NO_WINDOW).spawn()?;
                }
                return Ok(());
            }
        }
        Command::new("ollama").arg("serve").creation_flags(NO_WINDOW).spawn().map_err(|_| Error::Msg("Ollama is niet gevonden. Installeer het eerst.".into()))?;
        return Ok(());
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Command::new("ollama").arg("serve").spawn().map_err(|_| Error::Msg("Ollama is niet gevonden. Installeer het eerst.".into()))?;
        Ok(())
    }
}

#[tauri::command]
async fn pull_llm(app: AppHandle, state: St<'_>, id: String) -> Result<()> {
    let m = state.manifest.llm(&id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let id2 = id.clone();
    ollama::pull(&c, ollama::DEFAULT_BASE, &m.ollama_tag, move |p| {
        let _ = app.emit("download", DownloadEvent { kind: "llm", id: id2.clone(), downloaded: p.completed, total: p.total, status: p.status });
    })
    .await
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[tauri::command]
async fn transcribe_file(
    app: AppHandle,
    state: St<'_>,
    path: String,
    whisper_id: String,
    language: String,
    hint: Option<String>,
    denoise: Option<bool>,
    subject: Option<String>,
    keep_audio: Option<bool>,
    speakers: Option<u8>,
) -> Result<Item> {
    let subject = clean_subject(subject.as_deref());
    let keep_audio = keep_audio.unwrap_or(false);
    let hint: Option<String> = hint.map(|h| h.trim().chars().take(200).collect::<String>()).filter(|h| !h.is_empty());
    let denoise = denoise.unwrap_or(false);
    let st = state.inner().clone();
    let w = st.manifest.whisper(&whisper_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let model = st.models_dir().join(&w.file);
    let lang = if language == "auto" { None } else { Some(language) };
    let src = PathBuf::from(&path);
    let source_name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let title = src.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Les".into());

    tokio::task::spawn_blocking(move || -> Result<Item> {
        let emit = |app: &AppHandle, stage: &str, done: usize| {
            let _ = app.emit("stage", StageEvent { stage: stage.into(), done, total: 100 });
        };
        emit(&app, "decoderen", 0);
        let mut audio = transcribe::decode_to_16k_mono(&src)?;
        let kept = keep_audio.then(|| audio::encode(&audio));
        let original = speakers.is_some().then(|| audio.clone());
        if denoise {
            emit(&app, "ontruisen", 0);
            audio = denoise::denoise_16k(&audio);
        }
        emit(&app, "transcriberen", 0);
        let run = |gpu: bool| {
            let a = app.clone();
            let opts = transcribe::TranscribeOptions { language: lang.clone(), use_gpu: gpu, denoise, ..Default::default() };
            transcribe::Transcriber::load(&model, gpu)?.run(
                &audio,
                &opts,
                hint.as_deref(),
                Some(move |p: i32| emit(&a, "transcriberen", p.clamp(0, 100) as usize)),
            )
        };
        // Lukt de GPU niet (oude driver, geen Vulkan), dan proberen we het met de processor.
        let segments = match run(true) {
            Ok(s) => s,
            Err(_) => run(false)?,
        };
        if segments.is_empty() {
            return Err(Error::Msg("Er is geen spraak herkend in dit bestand.".into()));
        }
        let mut item = Item {
            id: new_id(),
            title,
            source_name,
            created_ms: now_ms(),
            transcript: segments,
            notes: None,
            marks: vec![],
            subject,
            own_notes: vec![],
            documents: vec![],
            has_audio: false,
            speakers: vec![],
            speaker_names: vec![],
        };
        if let (Some(n), Some(a)) = (speakers, &original) {
            emit(&app, "sprekers", 0);
            item.speakers = diarize::speakers_for(a, &item.transcript, (n > 0).then_some(n as usize));
        }
        if let Some(a) = kept {
            item.has_audio = st.library.save_audio(&item.id, &a).is_ok();
        }
        st.library.save(&item)?;
        Ok(item)
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))?
}

#[tauri::command]
async fn generate_notes(
    app: AppHandle,
    state: St<'_>,
    id: String,
    llm_id: String,
    subject: Option<String>,
    language: String,
    profile: Option<String>,
    template_id: Option<String>,
) -> Result<Notes> {
    let template = template_id.as_deref().and_then(|id| find_template(&state.data_dir, id));
    let m = state.manifest.llm(&llm_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let status = ollama::status(&c, ollama::DEFAULT_BASE).await;
    if !status.running {
        return Err(Error::OllamaDown);
    }
    if !ollama::has_model(&status.models, &m.ollama_tag) {
        return Err(Error::Msg(format!("Het model {} is nog niet geïnstalleerd. Open de installatiewizard.", m.ollama_tag)));
    }
    let mut item = state.library.load(&id)?;
    let llm = ollama::OllamaLlm::new(&m.ollama_tag, m.num_ctx)?;
    let highlights = notes::highlights_from_marks(&item.transcript, &item.marks);
    let opts = NotesOptions {
        language,
        subject: subject.filter(|s| !s.trim().is_empty()),
        profile: profile::Profile::parse(profile.as_deref().unwrap_or("")),
        highlights: highlights.iter().map(|h| h.text.clone()).collect(),
        own_notes: item
            .own_notes
            .iter()
            .filter(|n| !n.text.trim().is_empty())
            .map(|n| match n.at_ms {
                Some(at) => format!("[{}] {}", formats::clock(at), n.text.trim()),
                None => n.text.trim().to_string(),
            })
            .collect(),
        sections: template.map(|t| t.sections).unwrap_or_default(),
        documents: item.documents.iter().map(|d| format!("[{}]\n{}", d.name, d.text)).collect::<Vec<_>>().join("\n\n"),
    };
    let subject_for_prompt = if opts.subject.is_none() && !item.subject.is_empty() { Some(item.subject.clone()) } else { None };
    let opts = NotesOptions { subject: opts.subject.clone().or(subject_for_prompt), ..opts };
    let app2 = app.clone();
    let labeled: Vec<notes::Segment> = item
        .transcript
        .iter()
        .enumerate()
        .map(|(i, s)| match item.speaker_of(i) {
            Some(name) => notes::Segment { text: format!("{name}: {}", s.text), ..s.clone() },
            None => s.clone(),
        })
        .collect();
    let result = notes::generate_notes(&llm, &labeled, m.num_ctx, &opts, move |p| {
        let _ = app2.emit("stage", StageEvent { stage: p.stage, done: p.done, total: p.total });
    })
    .await?;
    let mut result = result;
    result.highlights = highlights;
    result.own_notes = item.own_notes.clone();
    if !result.title.trim().is_empty() {
        item.title = result.title.clone();
    }
    item.notes = Some(result.clone());
    state.library.save(&item)?;
    Ok(result)
}

#[tauri::command]
fn list_library(state: St<'_>) -> Vec<Summary> {
    state.library.list()
}

#[tauri::command]
fn get_item(state: St<'_>, id: String) -> Result<Item> {
    state.library.load(&id)
}

#[tauri::command]
fn save_notes(state: St<'_>, id: String, notes: Notes) -> Result<()> {
    let mut item = state.library.load(&id)?;
    if !notes.title.trim().is_empty() {
        item.title = notes.title.clone();
    }
    item.own_notes = notes.own_notes.clone();
    item.notes = Some(notes);
    state.library.save(&item)
}

fn clean_subject(s: Option<&str>) -> String {
    s.unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(80).collect()
}

/// Namen voor de sprekers van een les (bv. "Docent", "Student").
#[tauri::command]
fn set_speaker_names(state: St<'_>, id: String, names: Vec<String>) -> Result<()> {
    let mut item = state.library.load(&id)?;
    item.speaker_names = names.into_iter().take(10).map(|n| n.chars().filter(|c| !c.is_control()).take(40).collect()).collect();
    state.library.save(&item)
}

/// Zet het vak van een les (leeg = geen vak).
#[tauri::command]
fn set_item_subject(state: St<'_>, id: String, subject: String) -> Result<()> {
    let mut item = state.library.load(&id)?;
    item.subject = clean_subject(Some(&subject));
    state.library.save(&item)
}

#[tauri::command]
async fn search_library(state: St<'_>, query: String) -> Result<Vec<Hit>> {
    let st = state.inner().clone();
    tokio::task::spawn_blocking(move || st.library.search(&query, 60)).await.map_err(|e| Error::Msg(e.to_string()))
}

#[tauri::command]
fn delete_item(state: St<'_>, id: String) -> Result<()> {
    state.library.delete(&id)
}

const MONTHS: [&str; 12] = [
    "januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december",
];

/// (jaar, maand, dag) in UTC uit milliseconden, zonder extra bibliotheek (Howard Hinnant).
fn civil(ms: u64) -> (i64, i64, i64) {
    let z = (ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

/// "25 november 2026"
fn dutch_date(ms: u64) -> String {
    let (y, m, d) = civil(ms);
    format!("{d} {} {y}", MONTHS[(m - 1) as usize])
}

const MONTHS_EN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const MONTHS_FR: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const MONTHS_DE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const MONTHS_AR: [&str; 12] = ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"];

/// Datum in de taal van de app.
fn local_date(ms: u64, lang: profile::Lang) -> String {
    let (y, m, d) = civil(ms);
    let i = (m - 1) as usize;
    match lang {
        profile::Lang::Nl => dutch_date(ms),
        profile::Lang::En => format!("{d} {} {y}", MONTHS_EN[i]),
        profile::Lang::Fr => format!("{d} {} {y}", MONTHS_FR[i]),
        profile::Lang::De => format!("{d}. {} {y}", MONTHS_DE[i]),
        profile::Lang::Ar => format!("{d} {} {y}", MONTHS_AR[i]),
    }
}

/// "2026-11-25"
fn iso_date(ms: u64) -> String {
    let (y, m, d) = civil(ms);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Exporteert de leerstof als "pdf", "md", "docx" of "anki" (kaartjes, tab-gescheiden).
/// Zet leerstof om naar bytes in het gekozen formaat, met de opmaak van een sjabloon.
fn render_notes(notes: &Notes, format: &str, credit: Option<String>, lang: profile::Lang, template: Option<&Template>, exam: bool) -> Result<Vec<u8>> {
    let now = now_ms();
    let style = template.map(|t| t.style()).unwrap_or_default();
    let logo = match template {
        Some(t) if t.hide_logo => None,
        Some(t) => match t.logo_bytes() {
            Some(bytes) => Some(pdf::Logo { ext: templates::image_kind(&bytes).unwrap_or("png").into(), bytes }),
            None => Some(pdf::Logo { ext: "png".into(), bytes: LOGO_PNG.to_vec() }),
        },
        None => Some(pdf::Logo { ext: "png".into(), bytes: LOGO_PNG.to_vec() }),
    };
    Ok(match format {
        "pdf" => pdf::render_pdf(notes, &pdf::PdfOptions { app_name: APP_NAME.into(), credit, date: local_date(now, lang), lang, logo, style, exam })?,
        "md" => markdown::render_markdown(
            notes,
            &markdown::MarkdownOptions { app_name: APP_NAME.into(), credit, date: local_date(now, lang), date_iso: iso_date(now), lang, exam, ..Default::default() },
        )
        .into_bytes(),
        "docx" => docx::render_docx(notes, &docx::DocxOptions { app_name: APP_NAME.into(), credit, date: local_date(now, lang), lang, style, exam }),
        "anki" => {
            let (tsv, count) = formats::to_anki(notes, &notes.title);
            if count == 0 {
                // Wordt in de app vertaald (errText).
                return Err(Error::Msg("Er zijn geen begrippen of vragen om kaartjes van te maken.".into()));
            }
            tsv.into_bytes()
        }
        other => return Err(Error::Msg(format!("Onbekend formaat: {other}"))),
    })
}

/// Exporteert de leerstof als "pdf", "md", "docx" of "anki" (kaartjes, tab-gescheiden).
#[tauri::command]
async fn export_notes(
    state: St<'_>,
    notes: Notes,
    path: String,
    format: String,
    credit: Option<String>,
    lang: Option<String>,
    template_id: Option<String>,
) -> Result<()> {
    let lang = profile::Lang::parse(lang.as_deref().unwrap_or("nl"));
    let credit = credit.filter(|c| !c.trim().is_empty());
    let template = template_id.as_deref().and_then(|id| find_template(&state.data_dir, id));
    tokio::task::spawn_blocking(move || -> Result<()> {
        let bytes = render_notes(&notes, &format, credit, lang, template.as_ref(), false)?;
        std::fs::write(&path, bytes)?;
        Ok(())
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))?
}

// ---------- Delen met klasgenoten (lokaal netwerk, versleuteld) ----------

/// Wat er over het netwerk gaat. Alleen tekst; nooit audio.
#[derive(serde::Serialize, serde::Deserialize)]
struct SharePackage {
    version: u32,
    from: String,
    title: String,
    #[serde(default)]
    subject: String,
    created_ms: u64,
    notes: Option<Notes>,
    #[serde(default)]
    transcript: Vec<notes::Segment>,
    #[serde(default)]
    marks: Vec<u64>,
}

#[derive(Serialize)]
struct ShareInfo {
    code: String,
    addresses: Vec<String>,
}

#[derive(Serialize, Clone)]
struct ShareEvent {
    /// "sent" | "wrong_code" | "failed" | "stopped"
    state: &'static str,
    left: u32,
    message: String,
}

#[tauri::command]
fn share_start(
    app: AppHandle,
    state: St<'_>,
    id: String,
    include_transcript: bool,
    include_own_notes: bool,
    from: Option<String>,
) -> Result<ShareInfo> {
    let item = state.library.load(&id)?;
    let mut notes_out = item.notes.clone();
    if !include_own_notes {
        if let Some(n) = notes_out.as_mut() {
            n.own_notes.clear();
        }
    }
    let pkg = SharePackage {
        version: 1,
        from: from.unwrap_or_default().chars().filter(|c| !c.is_control()).take(60).collect(),
        title: item.title.clone(),
        subject: item.subject.clone(),
        created_ms: item.created_ms,
        notes: notes_out,
        transcript: if include_transcript || item.notes.is_none() { item.transcript.clone() } else { vec![] },
        marks: if include_transcript { item.marks.clone() } else { vec![] },
    };
    let payload = serde_json::to_vec(&pkg)?;
    // Vorig delen stoppen.
    if let Some(old) = state.sharing.lock().unwrap().take() {
        old.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    let listener = std::net::TcpListener::bind(("0.0.0.0", 0)).map_err(|e| Error::Msg(format!("Delen starten mislukt: {e}")))?;
    let port = listener.local_addr()?.port();
    let code = share::ShareCode::random();
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    *state.sharing.lock().unwrap() = Some(stop.clone());

    let (ch, stop_b) = (code.channel, stop.clone());
    std::thread::spawn(move || share::run_beacon(ch, port, stop_b));
    let code2 = code.clone();
    std::thread::spawn(move || {
        let app2 = app.clone();
        let result = share::serve(listener, &code2, &payload, stop.clone(), move |ev| {
            let e = match ev {
                share::ServeEvent::WrongCode { left } => ShareEvent { state: "wrong_code", left, message: String::new() },
                share::ServeEvent::Sent { to } => ShareEvent { state: "sent", left: 0, message: to },
            };
            let _ = app2.emit("share", e);
        });
        let stopped_by_user = stop.load(std::sync::atomic::Ordering::SeqCst);
        stop.store(true, std::sync::atomic::Ordering::SeqCst); // ook de baken stoppen
        if let Err(e) = result {
            let _ = app.emit("share", ShareEvent { state: if stopped_by_user { "stopped" } else { "failed" }, left: 0, message: e.to_string() });
        }
    });
    Ok(ShareInfo { code: code.display(), addresses: share::local_ips().into_iter().map(|ip| format!("{ip}:{port}")).collect() })
}

#[tauri::command]
fn share_stop(state: St<'_>) {
    if let Some(s) = state.sharing.lock().unwrap().take() {
        s.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Haalt een gedeelde les op. `address` is optioneel ("192.168.1.5:50123") als zoeken niet lukt.
#[tauri::command]
async fn share_receive(state: St<'_>, code: String, address: Option<String>) -> Result<Item> {
    let code = share::ShareCode::parse(&code).ok_or_else(|| Error::Msg("Ongeldige code. Een code ziet eruit als 47-382915.".into()))?;
    let manual: Option<std::net::SocketAddr> = match address.as_deref().map(str::trim).filter(|a| !a.is_empty()) {
        Some(a) => Some(a.parse().map_err(|_| Error::Msg("Ongeldig adres. Gebruik de vorm 192.168.1.5:50123.".into()))?),
        None => None,
    };
    let st = state.inner().clone();
    tokio::task::spawn_blocking(move || -> Result<Item> {
        let addr = match manual {
            Some(a) => a,
            None => share::find(code.channel, std::time::Duration::from_secs(12))?,
        };
        let data = share::receive(addr, &code)?;
        let pkg: SharePackage = serde_json::from_slice(&data).map_err(|_| Error::Msg("Dit is geen geldige gedeelde les.".into()))?;
        if pkg.version != 1 {
            return Err(Error::Msg("Deze les komt uit een nieuwere versie van Observer. Werk de app bij.".into()));
        }
        let clip = |s: &str, n: usize| s.chars().filter(|c| !c.is_control() || *c == '\n').take(n).collect::<String>();
        let from = clip(pkg.from.trim(), 60);
        let item = Item {
            id: new_id(),
            title: clip(pkg.title.trim(), 200),
            source_name: if from.is_empty() { "Gedeeld".into() } else { format!("Gedeeld door {from}") },
            created_ms: pkg.created_ms.min(now_ms()),
            transcript: pkg.transcript,
            notes: pkg.notes,
            marks: pkg.marks,
            subject: clean_subject(Some(&pkg.subject)),
            own_notes: vec![],
            documents: vec![],
            has_audio: false,
            speakers: vec![],
            speaker_names: vec![],
        };
        if item.transcript.is_empty() && item.notes.is_none() {
            return Err(Error::Msg("De gedeelde les is leeg.".into()));
        }
        st.library.save(&item)?;
        Ok(item)
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))?
}

#[derive(Serialize)]
struct TranslateResult {
    item: Item,
    /// `true` als de notities vertaald werden.
    translated: bool,
    /// `false` als een deel in de originele taal bleef (het model gaf geen bruikbaar antwoord).
    complete: bool,
}

/// Zet een (gedeelde) les in de taal van deze gebruiker, als ze in een andere taal geschreven is.
/// `language` zoals voor het taalmodel ("Nederlands", "English" …), `lang_code` zoals "nl" of "en".
/// Alleen de notities en de titel; transcript, citaten en eigen notities blijven letterlijk.
#[tauri::command]
async fn translate_item(state: St<'_>, id: String, llm_id: String, language: String, lang_code: String) -> Result<TranslateResult> {
    let mut item = state.library.load(&id)?;
    let Some(notes) = item.notes.clone() else {
        return Ok(TranslateResult { item, translated: false, complete: true });
    };
    match scribe_core::translate::detect_lang(&scribe_core::translate::sample(&notes)) {
        Some(from) if from != lang_code => {}
        // Al in de goede taal, of niet zeker welke taal: niets doen.
        _ => return Ok(TranslateResult { item, translated: false, complete: true }),
    }
    let m = state.manifest.llm(&llm_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let status = ollama::status(&c, ollama::DEFAULT_BASE).await;
    if !status.running {
        return Err(Error::OllamaDown);
    }
    if !ollama::has_model(&status.models, &m.ollama_tag) {
        return Err(Error::Msg(format!("Het model {} is nog niet geïnstalleerd. Open de installatiewizard.", m.ollama_tag)));
    }
    let llm = ollama::OllamaLlm::new(&m.ollama_tag, m.num_ctx)?;
    let t = scribe_core::translate::translate_notes(&llm, &notes, &item.title, &language).await?;
    let title: String = t.title.trim().chars().filter(|c| !c.is_control()).take(200).collect();
    if !title.is_empty() {
        item.title = title;
    }
    item.notes = Some(t.notes);
    state.library.save(&item)?;
    Ok(TranslateResult { item, translated: true, complete: t.complete })
}

// ---------- Audio, documenten, vragen ----------

/// Audio van een les als WAV (rechtstreeks als bytes, niet als JSON).
#[tauri::command]
async fn get_audio(state: St<'_>, id: String) -> Result<tauri::ipc::Response> {
    let st = state.inner().clone();
    let wav = tokio::task::spawn_blocking(move || st.library.load_audio(&id).map(|m| audio::to_wav(&m)))
        .await
        .map_err(|e| Error::Msg(e.to_string()))??;
    Ok(tauri::ipc::Response::new(wav))
}

#[tauri::command]
fn delete_audio(state: St<'_>, id: String) -> Result<()> {
    state.library.delete_audio(&id)?;
    let mut item = state.library.load(&id)?;
    item.has_audio = false;
    state.library.save(&item)
}

#[tauri::command]
async fn attach_document(state: St<'_>, id: String, path: String) -> Result<Item> {
    let st = state.inner().clone();
    tokio::task::spawn_blocking(move || -> Result<Item> {
        let doc = docs::extract(Path::new(&path))?;
        let mut item = st.library.load(&id)?;
        if item.documents.len() >= 10 {
            return Err(Error::Msg("Maximaal 10 documenten per les.".into()));
        }
        item.documents.retain(|d| d.name != doc.name);
        item.documents.push(doc);
        st.library.save(&item)?;
        Ok(item)
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))?
}

#[tauri::command]
fn remove_document(state: St<'_>, id: String, index: usize) -> Result<Item> {
    let mut item = state.library.load(&id)?;
    if index < item.documents.len() {
        item.documents.remove(index);
    }
    state.library.save(&item)?;
    Ok(item)
}

/// Vaktermen uit documenten (voor de Whisper-hint vóór het transcriberen).
#[tauri::command]
async fn document_keywords(paths: Vec<String>) -> Result<String> {
    tokio::task::spawn_blocking(move || {
        let text: String = paths.iter().take(10).filter_map(|p| docs::extract(Path::new(p)).ok()).map(|d| d.text).collect::<Vec<_>>().join("\n");
        docs::keywords(&text, 15).join(", ")
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))
}

/// Alle passages van alle lessen (voor de chat).
fn passages(lib: &Library, subject: Option<&str>) -> Vec<ask::Passage> {
    let mut out = Vec::new();
    for it in lib.items() {
        if let Some(s) = subject.filter(|s| !s.is_empty()) {
            if !same_subject(&it.subject, s) {
                continue;
            }
        }
        let p = |kind: &str, at_ms: Option<u64>, text: String| ask::Passage { item_id: it.id.clone(), title: it.title.clone(), kind: kind.into(), at_ms, text };
        if let Some(n) = &it.notes {
            out.push(p("notes", None, n.summary.clone()));
            for k in &n.key_terms {
                out.push(p("notes", None, format!("{}: {}", k.term, k.explanation)));
            }
            for sec in &n.sections {
                out.push(p("notes", None, format!("{}: {}", sec.heading, sec.content)));
            }
        }
        for o in &it.own_notes {
            out.push(p("own", o.at_ms, o.text.clone()));
        }
        for d in &it.documents {
            for chunk in d.text.chars().collect::<Vec<_>>().chunks(900) {
                out.push(p("doc", None, chunk.iter().collect()));
            }
        }
        out.extend(ask::transcript_passages(&it.id, &it.title, &it.transcript));
    }
    out
}

#[tauri::command]
async fn ask_library(
    state: St<'_>,
    question: String,
    llm_id: String,
    language: String,
    history: Option<Vec<ask::ChatTurn>>,
    subject: Option<String>,
) -> Result<ask::Answer> {
    let question: String = question.trim().chars().take(1000).collect();
    if question.is_empty() {
        return Err(Error::Msg("Stel een vraag.".into()));
    }
    let m = state.manifest.llm(&llm_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let status = ollama::status(&c, ollama::DEFAULT_BASE).await;
    if !status.running {
        return Err(Error::OllamaDown);
    }
    let st = state.inner().clone();
    let subject2 = subject.clone();
    let budget = ((m.num_ctx.saturating_sub(2500)) as f64 * 2.2) as usize;
    let q2 = question.clone();
    let found = tokio::task::spawn_blocking(move || ask::retrieve(&q2, &passages(&st.library, subject2.as_deref()), budget.clamp(2000, 9000), 10))
        .await
        .map_err(|e| Error::Msg(e.to_string()))?;
    let llm = ollama::OllamaLlm::new(&m.ollama_tag, m.num_ctx)?;
    let opts = NotesOptions { language, ..Default::default() };
    ask::ask(&llm, &question, found, &history.unwrap_or_default(), &opts).await
}

// ---------- MCP-server (observer --mcp) ----------

struct McpLib {
    lib: Library,
    enabled: bool,
}

const MCP_OFF: &str = "Observer staat niet open voor andere apps. Zet het aan in Observer → Instellingen → Koppelen met AI-apps.";

impl scribe_core::mcp::Source for McpLib {
    fn list(&self, subject: Option<&str>) -> serde_json::Value {
        if !self.enabled {
            return serde_json::json!({ "error": MCP_OFF });
        }
        let v: Vec<_> = self
            .lib
            .list()
            .into_iter()
            .filter(|s| subject.is_none_or(|x| same_subject(&s.subject, x)))
            .map(|s| serde_json::json!({ "id": s.id, "title": s.title, "subject": s.subject, "date": iso_date(s.created_ms), "has_notes": s.has_notes }))
            .collect();
        serde_json::json!(v)
    }
    fn search(&self, query: &str) -> serde_json::Value {
        if !self.enabled {
            return serde_json::json!({ "error": MCP_OFF });
        }
        serde_json::to_value(self.lib.search(query, 30)).unwrap_or_default()
    }
    fn get(&self, id: &str, transcript: bool) -> Option<serde_json::Value> {
        if !self.enabled {
            return Some(serde_json::json!({ "error": MCP_OFF }));
        }
        let it = self.lib.load(id).ok()?;
        Some(serde_json::json!({
            "id": it.id, "title": it.title, "subject": it.subject, "date": iso_date(it.created_ms),
            "notes": it.notes.map(|mut n| { n.own_notes.clear(); n }),
            "transcript": if transcript { it.transcript.iter().map(|s| format!("[{}] {}", formats::clock(s.start_ms), s.text)).collect::<Vec<_>>() } else { vec![] },
        }))
    }
    fn subjects(&self) -> serde_json::Value {
        if !self.enabled {
            return serde_json::json!({ "error": MCP_OFF });
        }
        let mut m: std::collections::BTreeMap<String, usize> = Default::default();
        for s in self.lib.list() {
            if !s.subject.is_empty() {
                *m.entry(s.subject).or_default() += 1;
            }
        }
        serde_json::json!(m)
    }
}

/// Dezelfde map als Tauri's app_data_dir voor "be.observer.app".
fn data_dir_without_app() -> Option<PathBuf> {
    const ID: &str = "be.observer.app";
    if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(ID))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support").join(ID))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|p| p.join(ID))
    }
}

fn mcp_enabled(data_dir: &Path) -> bool {
    std::fs::read(data_dir.join("prefs.json"))
        .ok()
        .and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok())
        .and_then(|v| v.get("mcpEnabled").and_then(|b| b.as_bool()))
        .unwrap_or(false)
}

/// Start de MCP-server op stdin/stdout. Geeft `true` als de app in MCP-modus draaide.
pub fn run_mcp_if_requested() -> bool {
    if !std::env::args().any(|a| a == "--mcp") {
        return false;
    }
    let Some(dir) = data_dir_without_app() else { return true };
    let enabled = mcp_enabled(&dir);
    let vault = if enabled { Vault::open_or_create(KEYCHAIN_SERVICE).ok() } else { None };
    let src = McpLib { lib: Library::new(dir.join("library"), vault), enabled };
    let stdin = std::io::stdin();
    let _ = scribe_core::mcp::serve(&src, stdin.lock(), std::io::stdout(), env!("CARGO_PKG_VERSION"));
    true
}

#[derive(Serialize)]
struct McpInfo {
    command: String,
    config: String,
}

/// Opent een hulppagina in de standaardbrowser. Alleen https-links naar een vaste lijst sites,
/// zodat de webview nooit iets anders kan laten openen.
#[tauri::command]
fn open_link(url: String) -> Result<()> {
    const HOSTS: [&str; 5] = ["www.notion.so", "notion.so", "app.todoist.com", "todoist.com", "www.notion.com"];
    // Van GitHub alleen de eigen repo (uitleg zoals docs/SHARING.md), niet heel github.com.
    const REPO: &str = "https://github.com/CBNO-GIT/Knoxec-Observer/";
    let rest = url.strip_prefix("https://").ok_or_else(|| Error::Msg("Deze link kan niet geopend worden.".into()))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let safe = url.chars().all(|c| c.is_ascii_graphic()) && !url.contains(['"', '\\', '^', '&', '|', '<', '>']);
    // Geen ".." of "%": anders kon een pad als /Knoxec-Observer/../../iets toch elders op GitHub uitkomen.
    let in_repo = url.strip_prefix(REPO).is_some_and(|p| !p.contains("..") && p.chars().all(|c| c.is_ascii_alphanumeric() || "/._-#".contains(c)));
    if !(HOSTS.contains(&host) || in_repo) || !safe {
        return Err(Error::Msg("Deze link kan niet geopend worden.".into()));
    }
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer.exe").arg(&url).spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|_| Error::Msg("Deze link kan niet geopend worden.".into()))
}

/// Wat de gebruiker in Claude Desktop (of een andere MCP-app) moet invullen.
#[tauri::command]
fn mcp_info() -> McpInfo {
    let exe = mcp_command();
    let config = serde_json::to_string_pretty(&serde_json::json!({ "mcpServers": { "observer": { "command": exe, "args": ["--mcp"] } } })).unwrap_or_default();
    McpInfo { command: exe, config }
}

/// Het programma dat Claude Desktop moet starten. In het Store-pakket is dat de alias observer.exe
/// (zie packaging/msix): alleen zo draait de MCP-server in het pakket en ziet hij dezelfde bibliotheek.
fn mcp_command() -> String {
    if is_packaged() {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Microsoft").join("WindowsApps").join("observer.exe").to_string_lossy().into_owned();
        }
    }
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------- Notion en Todoist ----------

/// Sleutels van de gebruiker, versleuteld bewaard (nooit in prefs.json).
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Integrations {
    notion_token: String,
    notion_parent: String,
    todoist_token: String,
}
const INT_BLOB: &str = "integrations";

#[derive(Serialize)]
struct IntegrationStatus {
    notion: bool,
    todoist: bool,
}

#[tauri::command]
fn integrations_status(state: St<'_>) -> IntegrationStatus {
    let i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    IntegrationStatus { notion: !i.notion_token.is_empty() && !i.notion_parent.is_empty(), todoist: !i.todoist_token.is_empty() }
}

#[tauri::command]
async fn set_notion(state: St<'_>, token: String, page: String) -> Result<()> {
    let token = token.trim().to_string();
    let page_id = integrations::notion_page_id(&page).ok_or_else(|| Error::Msg("Plak de link van een Notion-pagina (Delen → Link kopiëren).".into()))?;
    integrations::notion_check(&download::http_client()?, &token, &page_id).await?;
    let mut i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    i.notion_token = token;
    i.notion_parent = page_id;
    state.library.save_blob(INT_BLOB, &i)
}

#[tauri::command]
async fn set_todoist(state: St<'_>, token: String) -> Result<()> {
    let token = token.trim().to_string();
    integrations::todoist_check(&download::http_client()?, &token).await?;
    let mut i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    i.todoist_token = token;
    state.library.save_blob(INT_BLOB, &i)
}

#[tauri::command]
fn clear_integration(state: St<'_>, kind: String) -> Result<()> {
    let mut i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    match kind.as_str() {
        "notion" => {
            i.notion_token.clear();
            i.notion_parent.clear();
        }
        "todoist" => i.todoist_token.clear(),
        _ => {}
    }
    state.library.save_blob(INT_BLOB, &i)
}

/// Zet de leerstof als nieuwe pagina in Notion. Geeft de link.
#[tauri::command]
async fn export_notion(state: St<'_>, notes: Notes, lang: Option<String>) -> Result<String> {
    let i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    if i.notion_token.is_empty() {
        return Err(Error::Msg("Koppel eerst Notion in Instellingen.".into()));
    }
    let lang = profile::Lang::parse(lang.as_deref().unwrap_or("nl"));
    let title = if notes.title.trim().is_empty() { "Observer".to_string() } else { notes.title.trim().to_string() };
    integrations::notion_export(&download::http_client()?, &i.notion_token, &i.notion_parent, &title, integrations::notion_blocks(&notes, lang)).await
}

/// Actiepunten (of een herhaaltaak) naar Todoist. Geeft het aantal taken.
#[tauri::command]
async fn export_todoist(state: St<'_>, notes: Notes, lang: Option<String>) -> Result<usize> {
    let i: Integrations = state.library.load_blob(INT_BLOB).unwrap_or_default();
    if i.todoist_token.is_empty() {
        return Err(Error::Msg("Koppel eerst Todoist in Instellingen.".into()));
    }
    let lang = profile::Lang::parse(lang.as_deref().unwrap_or("nl"));
    integrations::todoist_export(&download::http_client()?, &i.todoist_token, integrations::todoist_tasks(&notes, notes.title.trim(), lang)).await
}

// ---------- Lessenrooster (ICS) ----------

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Calendar {
    source: String,
    ics: String,
    fetched_ms: u64,
}

const CAL_BLOB: &str = "calendar";

async fn fetch_ics(source: &str) -> Result<String> {
    let s = source.trim();
    let text = if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("webcal://") {
        let url = s.replacen("webcal://", "https://", 1);
        let resp = download::http_client()?
            .get(&url)
            .send()
            .await
            .map_err(|_| Error::Msg("De agenda kon niet opgehaald worden. Klopt de link en ben je online?".into()))?;
        if !resp.status().is_success() {
            return Err(Error::Msg(format!("De agenda gaf een fout ({}).", resp.status())));
        }
        let bytes = resp.bytes().await.map_err(|e| Error::Msg(e.to_string()))?;
        if bytes.len() > 10 * 1024 * 1024 {
            return Err(Error::Msg("Deze agenda is te groot.".into()));
        }
        String::from_utf8_lossy(&bytes).into_owned()
    } else {
        let p = Path::new(s);
        if std::fs::metadata(p)?.len() > 10 * 1024 * 1024 {
            return Err(Error::Msg("Deze agenda is te groot.".into()));
        }
        String::from_utf8_lossy(&std::fs::read(p)?).into_owned()
    };
    if !text.contains("BEGIN:VCALENDAR") {
        return Err(Error::Msg("Dit is geen agenda (ICS). Kopieer de ‘abonneren’- of ‘ICS’-link van je rooster.".into()));
    }
    Ok(text)
}

fn local_now(tz_offset_min: i64) -> ics::Local {
    ics::Local::from_total((now_ms() / 60_000) as i64 + tz_offset_min)
}

/// Koppelt een rooster (link of bestand). Geeft het aantal lessen in de komende 14 dagen.
#[tauri::command]
async fn set_calendar(state: St<'_>, source: String, tz_offset_min: i64) -> Result<usize> {
    let ics_text = fetch_ics(&source).await?;
    let now = local_now(tz_offset_min);
    let n = ics::occurrences(&ics_text, tz_offset_min, now, ics::Local::from_total(now.total() + 14 * 1440)).len();
    // Alleen een link onthouden we om te vernieuwen; bij een bestand bewaren we enkel de inhoud.
    let keep_source = if source.contains("://") { source.trim().to_string() } else { String::new() };
    state.library.save_blob(CAL_BLOB, &Calendar { source: keep_source, ics: ics_text, fetched_ms: now_ms() })?;
    Ok(n)
}

#[tauri::command]
fn clear_calendar(state: St<'_>) -> Result<()> {
    state.library.save_blob(CAL_BLOB, &Calendar::default())
}

#[derive(Serialize)]
struct CalendarInfo {
    linked: bool,
    source: String,
    fetched_ms: u64,
    events: Vec<ics::Occurrence>,
}

/// Lessen van 3 uur geleden tot `days` dagen vooruit. Een link wordt om de 6 uur vernieuwd.
#[tauri::command]
async fn calendar_events(state: St<'_>, days: Option<i64>, tz_offset_min: i64) -> Result<CalendarInfo> {
    let mut cal: Calendar = state.library.load_blob(CAL_BLOB).unwrap_or_default();
    if !cal.source.is_empty() && now_ms().saturating_sub(cal.fetched_ms) > 6 * 3_600_000 {
        if let Ok(fresh) = fetch_ics(&cal.source).await {
            cal.ics = fresh;
            cal.fetched_ms = now_ms();
            let _ = state.library.save_blob(CAL_BLOB, &cal);
        }
    }
    let now = local_now(tz_offset_min);
    let events = if cal.ics.is_empty() {
        vec![]
    } else {
        ics::occurrences(&cal.ics, tz_offset_min, ics::Local::from_total(now.total() - 180), ics::Local::from_total(now.total() + days.unwrap_or(7).clamp(1, 60) * 1440))
    };
    Ok(CalendarInfo { linked: !cal.ics.is_empty(), source: cal.source, fetched_ms: cal.fetched_ms, events })
}

// ---------- Sjablonen ----------
// Gewone JSON in de app-map (geen persoonlijke gegevens), zodat je ze kunt delen.

fn templates_path(data_dir: &Path) -> PathBuf {
    data_dir.join("templates.json")
}

fn user_templates(data_dir: &Path) -> Vec<Template> {
    std::fs::read(templates_path(data_dir))
        .ok()
        .and_then(|d| serde_json::from_slice::<Vec<Template>>(&d).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| t.sanitized().ok())
        .map(|t| Template { builtin: false, ..t })
        .collect()
}

fn write_user_templates(data_dir: &Path, list: &[Template]) -> Result<()> {
    let tmp = data_dir.join("templates.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(list)?)?;
    std::fs::rename(tmp, templates_path(data_dir))?;
    Ok(())
}

fn find_template(data_dir: &Path, id: &str) -> Option<Template> {
    if id.is_empty() {
        return None;
    }
    templates::builtins().into_iter().chain(user_templates(data_dir)).find(|t| t.id == id)
}

#[tauri::command]
fn list_templates(state: St<'_>) -> Vec<Template> {
    templates::builtins().into_iter().chain(user_templates(&state.data_dir)).collect()
}

/// Nieuw of bijgewerkt sjabloon. Ingebouwde sjablonen worden als kopie bewaard.
#[tauri::command]
fn save_template(state: St<'_>, template: Template) -> Result<Template> {
    let mut t = template.sanitized()?;
    let mut list = user_templates(&state.data_dir);
    if t.builtin || t.id.is_empty() || t.id.starts_with("builtin-") || !list.iter().any(|x| x.id == t.id) {
        t.id = format!("t-{:012x}", rand::random::<u64>() & 0xffff_ffff_ffff);
    }
    t.builtin = false;
    match list.iter_mut().find(|x| x.id == t.id) {
        Some(x) => *x = t.clone(),
        None => {
            if list.len() >= 50 {
                return Err(Error::Msg("Je hebt al 50 sjablonen. Verwijder er eerst een paar.".into()));
            }
            list.push(t.clone())
        }
    }
    write_user_templates(&state.data_dir, &list)?;
    Ok(t)
}

#[tauri::command]
fn delete_template(state: St<'_>, id: String) -> Result<()> {
    let list: Vec<Template> = user_templates(&state.data_dir).into_iter().filter(|t| t.id != id).collect();
    write_user_templates(&state.data_dir, &list)
}

/// Maakt een sjabloon uit een Word-document (.docx/.dotx): kleur van de koppen, lettertype,
/// tekst in kop- en voettekst en het eerste logo.
#[tauri::command]
fn import_word_template(state: St<'_>, path: String) -> Result<Template> {
    let t = templates::from_word(Path::new(&path))?;
    save_template(state, t)
}

/// Leest een gedeeld sjabloon (.json) in.
#[tauri::command]
fn import_template(state: St<'_>, path: String) -> Result<Template> {
    let meta = std::fs::metadata(&path)?;
    if meta.len() > 1024 * 1024 {
        return Err(Error::Msg("Dit bestand is te groot voor een sjabloon.".into()));
    }
    let t: Template = serde_json::from_slice(&std::fs::read(&path)?).map_err(|_| Error::Msg("Dit is geen geldig Observer-sjabloon.".into()))?;
    save_template(state, Template { id: String::new(), builtin: false, ..t })
}

#[tauri::command]
fn export_template(state: St<'_>, id: String, path: String) -> Result<()> {
    let t = find_template(&state.data_dir, &id).ok_or_else(|| Error::Msg("Sjabloon niet gevonden.".into()))?;
    let out = Template { id: String::new(), builtin: false, ..t };
    std::fs::write(path, serde_json::to_vec_pretty(&out)?)?;
    Ok(())
}

// ---------- Herhalen over dagen ----------

const SRS_BLOB: &str = "srs";

fn local_day(now: u64, tz_offset_min: i64) -> u64 {
    ((now as i64 - tz_offset_min * 60_000).max(0) as u64) / srs::DAY_MS
}

fn all_cards(lib: &Library) -> Vec<srs::Card> {
    lib.items()
        .iter()
        .filter_map(|it| it.notes.as_ref().map(|n| srs::cards_from(&it.id, &it.title, &it.subject, n)))
        .flatten()
        .collect()
}

/// De kaartjes die nu aan de beurt zijn. `tz_offset_min` = `new Date().getTimezoneOffset()`.
#[tauri::command]
async fn review_queue(state: St<'_>, subject: Option<String>, new_per_day: Option<u32>, tz_offset_min: Option<i64>) -> Result<srs::Queue> {
    let st = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let cards = all_cards(&st.library);
        let mut data: srs::SrsData = st.library.load_blob(SRS_BLOB).unwrap_or_default();
        let before = data.cards.len();
        srs::prune(&mut data, &cards);
        if data.cards.len() != before {
            let _ = st.library.save_blob(SRS_BLOB, &data);
        }
        let now = now_ms();
        let today = local_day(now, tz_offset_min.unwrap_or(0));
        srs::queue(&cards, &data, now, today, new_per_day.unwrap_or(20).clamp(0, 200), subject.as_deref().unwrap_or(""))
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))
}

#[tauri::command]
fn review_answer(state: St<'_>, card_id: String, grade: srs::Grade, tz_offset_min: Option<i64>) -> Result<srs::CardState> {
    let mut data: srs::SrsData = state.library.load_blob(SRS_BLOB).unwrap_or_default();
    let now = now_ms();
    let next = srs::answer(&mut data, &card_id, grade, now, local_day(now, tz_offset_min.unwrap_or(0)));
    state.library.save_blob(SRS_BLOB, &data)?;
    Ok(next)
}

// ---------- Vakdossier ----------

fn guide_blob(subject: &str) -> String {
    format!("guide-{}", srs::card_id("guide", "subject", &library::fold(subject.trim())))
}

fn same_subject(a: &str, b: &str) -> bool {
    library::fold(a.trim()) == library::fold(b.trim())
}

#[tauri::command]
fn get_guide(state: St<'_>, subject: String) -> Option<guide::StudyGuide> {
    state.library.load_blob(&guide_blob(&subject))
}

#[tauri::command]
async fn build_guide(
    app: AppHandle,
    state: St<'_>,
    subject: String,
    llm_id: String,
    language: String,
    profile: Option<String>,
    exam_questions: Option<usize>,
) -> Result<guide::StudyGuide> {
    let subject = clean_subject(Some(&subject));
    if subject.is_empty() {
        return Err(Error::Msg("Kies eerst een vak.".into()));
    }
    let m = state.manifest.llm(&llm_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let status = ollama::status(&c, ollama::DEFAULT_BASE).await;
    if !status.running {
        return Err(Error::OllamaDown);
    }
    if !ollama::has_model(&status.models, &m.ollama_tag) {
        return Err(Error::Msg(format!("Het model {} is nog niet geïnstalleerd. Open de installatiewizard.", m.ollama_tag)));
    }
    let mut lessons = Vec::new();
    let mut skipped = Vec::new();
    for it in state.library.items().into_iter().filter(|it| same_subject(&it.subject, &subject)) {
        match it.notes {
            Some(n) => lessons.push(guide::LessonInput { title: it.title, created_ms: it.created_ms, notes: n }),
            None => skipped.push(it.title),
        }
    }
    let _ = app.emit("stage", StageEvent { stage: "studiegids".into(), done: 0, total: 1 });
    let llm = ollama::OllamaLlm::new(&m.ollama_tag, m.num_ctx)?;
    let opts = guide::GuideOptions {
        subject: subject.clone(),
        notes: NotesOptions { language, profile: profile::Profile::parse(profile.as_deref().unwrap_or("")), ..Default::default() },
        num_ctx: m.num_ctx,
        exam_questions: exam_questions.unwrap_or(12),
    };
    let g = guide::build_guide(&llm, lessons, skipped, &opts, now_ms()).await?;
    state.library.save_blob(&guide_blob(&subject), &g)?;
    let _ = app.emit("stage", StageEvent { stage: "studiegids".into(), done: 1, total: 1 });
    Ok(g)
}

#[tauri::command]
async fn export_guide(
    state: St<'_>,
    subject: String,
    path: String,
    format: String,
    credit: Option<String>,
    lang: Option<String>,
    profile: Option<String>,
    template_id: Option<String>,
) -> Result<()> {
    let g: guide::StudyGuide = state.library.load_blob(&guide_blob(&subject)).ok_or_else(|| Error::Msg("Maak eerst de studiegids.".into()))?;
    let lang = profile::Lang::parse(lang.as_deref().unwrap_or("nl"));
    let template = template_id.as_deref().and_then(|id| find_template(&state.data_dir, id));
    // Rollen zonder oefenvragen krijgen een dossier in plaats van een studiegids (zie guide.rs).
    let practice = profile::Profile::parse(profile.as_deref().unwrap_or("")).practices();
    let title = match lang {
        _ if !practice => match lang {
            profile::Lang::Ar => format!("ملف {}", g.subject),
            _ => format!("Dossier {}", g.subject),
        },
        profile::Lang::Nl => format!("Studiegids {}", g.subject),
        profile::Lang::En => format!("Study guide {}", g.subject),
        profile::Lang::Fr => format!("Guide d'étude {}", g.subject),
        profile::Lang::De => format!("Lernleitfaden {}", g.subject),
        profile::Lang::Ar => format!("دليل الدراسة {}", g.subject),
    };
    let notes = g.to_notes(profile.as_deref().unwrap_or("student"), &title, |ms| local_date(ms, lang));
    let credit = credit.filter(|c| !c.trim().is_empty());
    tokio::task::spawn_blocking(move || -> Result<()> {
        std::fs::write(&path, render_notes(&notes, &format, credit, lang, template.as_ref(), true)?)?;
        Ok(())
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))?
}

/// Exporteert het transcript als ondertitels ("srt") of tekst met tijden ("txt").
#[tauri::command]
fn export_transcript(state: St<'_>, id: String, path: String, format: String) -> Result<()> {
    let mut item = state.library.load(&id)?;
    let names: Vec<Option<String>> = (0..item.transcript.len()).map(|i| item.speaker_of(i)).collect();
    for (s, n) in item.transcript.iter_mut().zip(names) {
        if let Some(n) = n {
            s.text = format!("{n}: {}", s.text);
        }
    }
    let text = match format.as_str() {
        "srt" => formats::to_srt(&item.transcript),
        "txt" => formats::to_txt(&item.title, &item.transcript),
        other => return Err(Error::Msg(format!("Onbekend formaat: {other}"))),
    };
    std::fs::write(&path, text)?;
    Ok(())
}

// ---------- Voorkeuren ----------
// Bewaard in de app-map op schijf (niet in de webview), zodat ze per computer gelden:
// zo verschijnt het welkomstscherm echt alleen de allereerste keer, ook na updates.

const MAX_PREFS_BYTES: usize = 64 * 1024;

#[tauri::command]
fn get_prefs(state: St<'_>) -> Option<serde_json::Value> {
    let data = std::fs::read(state.data_dir.join("prefs.json")).ok()?;
    serde_json::from_slice(&data).ok()
}

#[tauri::command]
fn set_prefs(state: St<'_>, prefs: serde_json::Value) -> Result<()> {
    if !prefs.is_object() {
        return Err(Error::Msg("Ongeldige voorkeuren".into()));
    }
    let bytes = serde_json::to_vec_pretty(&prefs)?;
    if bytes.len() > MAX_PREFS_BYTES {
        return Err(Error::Msg("Voorkeuren te groot".into()));
    }
    let path = state.data_dir.join("prefs.json");
    let tmp = state.data_dir.join("prefs.json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

#[derive(Serialize)]
struct AboutInfo {
    name: &'static str,
    author: &'static str,
    copyright: &'static str,
    license: &'static str,
    version: &'static str,
}

/// Naamsvermelding komt uit de Rust-code, niet uit instellingen.
#[tauri::command]
fn about() -> AboutInfo {
    AboutInfo { name: APP_NAME, author: APP_AUTHOR, copyright: APP_COPYRIGHT, license: "Apache-2.0", version: env!("CARGO_PKG_VERSION") }
}

// ---------- Live opnemen ----------

#[derive(Serialize, Clone)]
struct LiveState {
    running: bool,
    paused: bool,
}

#[derive(Serialize)]
struct LiveStatus {
    running: bool,
    paused: bool,
    elapsed_ms: u64,
    title: String,
    device_name: String,
    segments: Vec<notes::Segment>,
    marks: Vec<u64>,
    own_notes: Vec<OwnNote>,
}

#[tauri::command]
async fn list_microphones() -> Result<Vec<live::InputDevice>> {
    tokio::task::spawn_blocking(live::list_inputs).await.map_err(|e| Error::Msg(e.to_string()))?
}

#[tauri::command]
async fn start_live(
    app: AppHandle,
    state: St<'_>,
    device_id: Option<String>,
    device_name: Option<String>,
    whisper_id: String,
    language: String,
    title: String,
    hint: Option<String>,
    denoise: Option<bool>,
    subject: Option<String>,
    keep_audio: Option<bool>,
    speakers: Option<u8>,
) -> Result<()> {
    if state.live.lock().unwrap().is_some() {
        return Err(Error::Msg("Er loopt al een opname.".into()));
    }
    let w = state.manifest.whisper(&whisper_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let model = state.models_dir().join(&w.file);
    let opts = transcribe::TranscribeOptions {
        language: if language == "auto" { None } else { Some(language) },
        denoise: denoise.unwrap_or(false),
        ..Default::default()
    };
    let app2 = app.clone();
    let session = tokio::task::spawn_blocking(move || {
        live::start(model, device_id, opts, hint, keep_audio.unwrap_or(false), speakers.is_some(), move |ev| {
            let _ = app2.emit("live", ev);
        })
    })
    .await
    .map_err(|e| Error::Msg(e.to_string()))??;
    *state.live.lock().unwrap() = Some(LiveRun {
        session,
        title,
        device_name: device_name.unwrap_or_else(|| "Microfoon".into()),
        subject: clean_subject(subject.as_deref()),
        own_notes: vec![],
        speakers,
    });
    let _ = app.emit("live_state", LiveState { running: true, paused: false });
    Ok(())
}

#[tauri::command]
fn pause_live(app: AppHandle, state: St<'_>, paused: bool) -> Result<()> {
    let guard = state.live.lock().unwrap();
    let run = guard.as_ref().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
    run.session.set_paused(paused);
    let _ = app.emit("live_state", LiveState { running: true, paused });
    Ok(())
}

#[tauri::command]
fn live_status(state: St<'_>) -> LiveStatus {
    match state.live.lock().unwrap().as_ref() {
        Some(r) => LiveStatus {
            running: true,
            paused: r.session.is_paused(),
            elapsed_ms: r.session.elapsed_ms(),
            title: r.title.clone(),
            device_name: r.device_name.clone(),
            segments: r.session.segments(),
            marks: r.session.marks(),
            own_notes: r.own_notes.clone(),
        },
        None => LiveStatus {
            running: false,
            paused: false,
            elapsed_ms: 0,
            title: String::new(),
            device_name: String::new(),
            segments: vec![],
            marks: vec![],
            own_notes: vec![],
        },
    }
}

/// Eigen notitie tijdens live opnemen, met het huidige tijdstip.
#[tauri::command]
fn add_live_note(state: St<'_>, text: String) -> Result<OwnNote> {
    let mut guard = state.live.lock().unwrap();
    let run = guard.as_mut().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
    let text: String = text.trim().chars().filter(|c| !c.is_control()).take(1000).collect();
    if text.is_empty() {
        return Err(Error::Msg("Lege notitie".into()));
    }
    let note = OwnNote { at_ms: Some(run.session.elapsed_ms()), text };
    run.own_notes.push(note.clone());
    Ok(note)
}

#[tauri::command]
fn remove_live_note(state: St<'_>, index: usize) -> Result<()> {
    let mut guard = state.live.lock().unwrap();
    let run = guard.as_mut().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
    if index < run.own_notes.len() {
        run.own_notes.remove(index);
    }
    Ok(())
}

/// Markeert het huidige moment van de live-opname als belangrijk.
#[tauri::command]
fn mark_live(state: St<'_>) -> Result<u64> {
    let guard = state.live.lock().unwrap();
    let run = guard.as_ref().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
    Ok(run.session.mark())
}

/// "Wat heb ik gemist?": korte samenvatting van de laatste minuten van de live-opname.
#[tauri::command]
async fn catch_up(state: St<'_>, llm_id: String, language: String, profile: Option<String>, minutes: Option<u64>) -> Result<String> {
    let (segments, elapsed) = {
        let guard = state.live.lock().unwrap();
        let run = guard.as_ref().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
        (run.session.segments(), run.session.elapsed_ms())
    };
    let from = elapsed.saturating_sub(minutes.unwrap_or(5).clamp(1, 30) * 60_000);
    let recent: Vec<notes::Segment> = segments.into_iter().filter(|s| s.end_ms >= from).collect();
    let m = state.manifest.llm(&llm_id).ok_or_else(|| Error::Msg("Onbekend model".into()))?.clone();
    let c = ollama::client()?;
    let status = ollama::status(&c, ollama::DEFAULT_BASE).await;
    if !status.running {
        return Err(Error::OllamaDown);
    }
    if !ollama::has_model(&status.models, &m.ollama_tag) {
        return Err(Error::Msg(format!("Het model {} is nog niet geïnstalleerd. Open de installatiewizard.", m.ollama_tag)));
    }
    let llm = ollama::OllamaLlm::new(&m.ollama_tag, m.num_ctx)?;
    let opts = NotesOptions { language, profile: profile::Profile::parse(profile.as_deref().unwrap_or("")), ..Default::default() };
    notes::catch_up(&llm, &recent, &opts).await
}

/// Stopt de opname, verwerkt de laatste seconden en bewaart de les in de bibliotheek.
#[tauri::command]
async fn stop_live(app: AppHandle, state: St<'_>) -> Result<Item> {
    let run = state.live.lock().unwrap().take().ok_or_else(|| Error::Msg("Er loopt geen opname.".into()))?;
    let _ = app.emit("live_state", LiveState { running: false, paused: false });
    let LiveRun { session, title, device_name, subject, own_notes, speakers } = run;
    let marks = session.marks();
    let audio_handle = session.audio_handle();
    let voices_handle = session.voices_handle();
    let segments = tokio::task::spawn_blocking(move || session.stop()).await.map_err(|e| Error::Msg(e.to_string()))??;
    if segments.is_empty() {
        return Err(Error::Msg("Er is geen spraak herkend tijdens deze opname.".into()));
    }
    let item = Item {
        id: new_id(),
        title: if title.trim().is_empty() { "Live les".into() } else { title },
        source_name: format!("Live · {device_name}"),
        created_ms: now_ms(),
        transcript: segments,
        notes: None,
        marks,
        subject,
        own_notes,
        documents: vec![],
        has_audio: false,
        speakers: vec![],
        speaker_names: vec![],
    };
    let mut item = item;
    if let (Some(n), Some(v)) = (speakers, voices_handle) {
        let emb = std::mem::take(&mut *v.lock().unwrap());
        if emb.len() == item.transcript.len() {
            item.speakers = diarize::cluster(&emb, (n > 0).then_some(n as usize));
        }
    }
    if let Some(a) = audio_handle {
        let bytes = std::mem::take(&mut *a.lock().unwrap());
        if !bytes.is_empty() {
            item.has_audio = state.library.save_audio(&item.id, &bytes).is_ok();
        }
    }
    state.library.save(&item)?;
    Ok(item)
}

// ---------- Examenmodus ----------

#[derive(Serialize)]
struct ExamReport {
    /// Titel van de opname die nog liep en nu bewaard is.
    recording: Option<String>,
    /// Er liep een opname zonder herkende spraak: die is niet bewaard.
    recording_lost: bool,
    /// Er liep nog een deling, die nu gestopt is.
    sharing: bool,
    stopped: Vec<exam::Kind>,
    still_running: Vec<exam::Kind>,
}

/// Examenmodus, stap 1: een lopende opname bewaren, delen stoppen, en Ollama en andere
/// Observer-processen (zoals de MCP-server) afsluiten. Observer zelf sluit pas in stap 2,
/// zodat de gebruiker eerst ziet wat er gestopt is.
#[tauri::command]
async fn exam_prepare(app: AppHandle, state: St<'_>) -> Result<ExamReport> {
    let live = state.live.lock().unwrap().is_some();
    let (recording, recording_lost) = if live {
        match stop_live(app.clone(), state.clone()).await {
            Ok(item) => (Some(item.title), false),
            Err(_) => (None, true),
        }
    } else {
        (None, false)
    };
    let share = state.sharing.lock().unwrap().take();
    let sharing = share.is_some();
    if let Some(stop) = share {
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    let own = std::process::id();
    let r = tokio::task::spawn_blocking(move || exam::stop_all(own)).await.map_err(|e| Error::Msg(e.to_string()))?;
    Ok(ExamReport { recording, recording_lost, sharing, stopped: r.stopped, still_running: r.still_running })
}

/// Examenmodus, stap 2: Observer zelf sluiten.
#[tauri::command]
fn exam_quit(app: AppHandle) {
    app.exit(0);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            // Geen keychain? Dan bewaren we niets op schijf (zie library.rs).
            let vault = Vault::open_or_create(KEYCHAIN_SERVICE).ok();
            let library = Library::new(data_dir.join("library"), vault);
            app.manage(Arc::new(AppState { data_dir, manifest: manifest::load(), library, live: Mutex::new(None), sharing: Mutex::new(None) }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_setup_state,
            download_whisper,
            install_ollama,
            start_ollama,
            pull_llm,
            transcribe_file,
            generate_notes,
            list_library,
            get_item,
            save_notes,
            delete_item,
            export_notes,
            export_transcript,
            set_item_subject,
            set_speaker_names,
            search_library,
            list_templates,
            save_template,
            delete_template,
            import_template,
            import_word_template,
            set_calendar,
            integrations_status,
            set_notion,
            set_todoist,
            clear_integration,
            export_notion,
            export_todoist,
            clear_calendar,
            calendar_events,
            export_template,
            review_queue,
            review_answer,
            get_guide,
            build_guide,
            export_guide,
            add_live_note,
            share_start,
            share_stop,
            share_receive,
            translate_item,
            get_audio,
            delete_audio,
            attach_document,
            remove_document,
            document_keywords,
            ask_library,
            mcp_info,
            open_link,
            remove_live_note,
            get_prefs,
            set_prefs,
            about,
            list_microphones,
            start_live,
            pause_live,
            live_status,
            mark_live,
            catch_up,
            stop_live,
            exam_prepare,
            exam_quit,
        ])
        .run(tauri::generate_context!())
        .expect("fout bij starten van de app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_formatting() {
        assert_eq!(dutch_date(0), "1 januari 1970");
        // 2026-11-25 12:00 UTC
        assert_eq!(dutch_date(1_795_608_000_000), "25 november 2026");
        // schrikkeldag
        assert_eq!(dutch_date(1_709_164_800_000), "29 februari 2024");
        assert_eq!(iso_date(1_795_608_000_000), "2026-11-25");
        assert_eq!(iso_date(0), "1970-01-01");
        assert_eq!(local_date(1_795_608_000_000, profile::Lang::En), "25 November 2026");
        assert_eq!(local_date(1_795_608_000_000, profile::Lang::De), "25. November 2026");
        assert_eq!(local_date(1_795_608_000_000, profile::Lang::Fr), "25 novembre 2026");
    }
}
