//! Examenmodus: alles van Observer en Ollama stoppen, zodat er tijdens een examen niets meer van draait.
//!
//! Toezichtsoftware (Safe Exam Browser, Respondus, Proctorio en dergelijke) kijkt welke programma's er
//! draaien. Een programma dat kan opnemen of een taalmodel op de achtergrond kan dan als verdacht
//! gemeld worden, ook als de student het niet gebruikt. Daarom sluiten we alles echt af. We verbergen
//! niets: wat gestopt is, staat niet meer in de lijst met processen.
use serde::Serialize;
use std::time::{Duration, Instant};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, Signal, System};

/// Soort proces dat de examenmodus stopt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Ollama: de server, de taalmodellen die erin geladen zijn, en het icoon in de taakbalk.
    Ollama,
    /// Een ander Observer-proces, bijvoorbeeld de MCP-server die Claude Desktop gestart heeft.
    Observer,
}

/// Wat gestopt is en wat nog draait. Elke soort komt hoogstens één keer voor.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Report {
    pub stopped: Vec<Kind>,
    pub still_running: Vec<Kind>,
}

/// Herkent een proces aan zijn naam. Exacte namen, zodat andere apps met "ollama" in hun naam
/// (zoals Ollamac) blijven draaien.
pub fn kind_of(name: &str) -> Option<Kind> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name).trim().to_ascii_lowercase();
    match base.as_str() {
        // Windows: "ollama app.exe" (taakbalk) en "ollama.exe" (server en modellen).
        // macOS: "Ollama" (de app) en "ollama" (server). Oudere versies: ollama_llama_server.
        "ollama" | "ollama.exe" | "ollama app" | "ollama app.exe" | "ollama_llama_server" | "ollama_llama_server.exe" => Some(Kind::Ollama),
        "observer" | "observer.exe" => Some(Kind::Observer),
        _ => None,
    }
}

/// Welke processen gestopt moeten worden. Observer zelf (`own`) niet: dat sluit pas als de gebruiker
/// het resultaat gezien heeft.
pub fn plan(procs: &[(u32, String)], own: u32) -> Vec<(u32, Kind)> {
    procs.iter().filter(|(pid, _)| *pid != own).filter_map(|(pid, name)| kind_of(name).map(|k| (*pid, k))).collect()
}

/// Vat samen: een soort is gestopt als ze er eerst was en nu niet meer.
pub fn summarize(before: &[(u32, Kind)], after: &[(u32, Kind)]) -> Report {
    let mut r = Report::default();
    for kind in [Kind::Ollama, Kind::Observer] {
        let was = before.iter().any(|(_, k)| *k == kind);
        let is = after.iter().any(|(_, k)| *k == kind);
        if is {
            r.still_running.push(kind);
        } else if was {
            r.stopped.push(kind);
        }
    }
    r
}

/// Een gestopt proces dat Observer zelf gestart had (bv. `ollama serve`), blijft op macOS en Linux als
/// "zombie" in de lijst staan tot Observer sluit. Het draait niet meer, dus telt het niet mee.
fn running(p: &Process) -> bool {
    p.status() != ProcessStatus::Zombie
}

fn snapshot(sys: &mut System) -> Vec<(u32, String)> {
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    sys.processes().iter().filter(|(_, p)| running(p)).map(|(pid, p)| (pid.as_u32(), p.name().to_string_lossy().into_owned())).collect()
}

/// Wacht tot geen van deze processen nog bestaat, hoogstens `limit`. Geeft terug wat nog leeft.
fn wait_gone(sys: &mut System, pids: &[Pid], limit: Duration) -> Vec<Pid> {
    let start = Instant::now();
    loop {
        sys.refresh_processes_specifics(ProcessesToUpdate::Some(pids), true, ProcessRefreshKind::nothing());
        let alive: Vec<Pid> = pids.iter().copied().filter(|p| sys.process(*p).is_some_and(running)).collect();
        if alive.is_empty() || start.elapsed() >= limit {
            return alive;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Stopt Ollama en andere Observer-processen. Eerst netjes (SIGTERM op macOS en Linux), daarna hard.
/// Op Windows bestaat netjes stoppen niet voor deze processen, dus meteen hard.
/// Een proces van een andere gebruiker (Ollama als systeemdienst op Linux) lukt niet: dat staat dan
/// in `still_running`.
pub fn stop_all(own: u32) -> Report {
    let Ok(mut sys) = System::new() else {
        return Report::default();
    };
    let before = plan(&snapshot(&mut sys), own);
    if before.is_empty() {
        return Report::default();
    }
    let pids: Vec<Pid> = before.iter().map(|(pid, _)| Pid::from_u32(*pid)).collect();
    for pid in &pids {
        if let Some(p) = sys.process(*pid) {
            if p.kill_with(Signal::Term).is_none() {
                p.kill();
            }
        }
    }
    let alive = wait_gone(&mut sys, &pids, Duration::from_secs(3));
    for pid in &alive {
        if let Some(p) = sys.process(*pid) {
            p.kill();
        }
    }
    if !alive.is_empty() {
        wait_gone(&mut sys, &alive, Duration::from_secs(2));
    }
    // Opnieuw kijken naar alles: de taakbalk-app van Ollama kan de server intussen herstart hebben.
    let after = plan(&snapshot(&mut sys), own);
    summarize(&before, &after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_ollama_and_observer_by_exact_name() {
        for name in ["ollama.exe", "ollama app.exe", "Ollama", "ollama", "OLLAMA.EXE", "ollama_llama_server.exe", "/Applications/Ollama.app/Contents/MacOS/Ollama", r"C:\Users\x\AppData\Local\Programs\Ollama\ollama app.exe"] {
            assert_eq!(kind_of(name), Some(Kind::Ollama), "{name}");
        }
        for name in ["observer.exe", "Observer.exe", "observer"] {
            assert_eq!(kind_of(name), Some(Kind::Observer), "{name}");
        }
        for name in ["Ollamac", "ollama-webui", "observer-helper", "explorer.exe", "chrome.exe", ""] {
            assert_eq!(kind_of(name), None, "{name}");
        }
    }

    #[test]
    fn plan_skips_own_process_and_other_apps() {
        let procs = vec![
            (10, "observer.exe".to_string()),
            (11, "observer.exe".to_string()),
            (20, "ollama app.exe".to_string()),
            (21, "ollama.exe".to_string()),
            (30, "Ollamac".to_string()),
            (40, "Code.exe".to_string()),
        ];
        assert_eq!(plan(&procs, 10), vec![(11, Kind::Observer), (20, Kind::Ollama), (21, Kind::Ollama)]);
    }

    #[test]
    fn summary_names_each_kind_once() {
        let before = vec![(1, Kind::Ollama), (2, Kind::Ollama), (3, Kind::Observer)];
        assert_eq!(summarize(&before, &[]), Report { stopped: vec![Kind::Ollama, Kind::Observer], still_running: vec![] });
        // Ollama als systeemdienst: niet te stoppen.
        assert_eq!(summarize(&before, &[(2, Kind::Ollama)]), Report { stopped: vec![Kind::Observer], still_running: vec![Kind::Ollama] });
        assert_eq!(summarize(&[], &[]), Report::default());
    }

    #[test]
    fn report_serializes_for_the_app() {
        let r = Report { stopped: vec![Kind::Ollama], still_running: vec![Kind::Observer] };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"stopped":["ollama"],"still_running":["observer"]}"#);
    }

    /// Stopt echt processen met de naam "ollama". Niet in de gewone testrun, want op een
    /// ontwikkel-pc zou dat je eigen Ollama stoppen. Uitvoeren met: cargo test -p scribe_core --lib exam -- --ignored
    #[test]
    #[ignore]
    #[cfg(unix)]
    fn stops_a_process_called_ollama() {
        let dir = std::env::temp_dir().join(format!("exam-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("ollama");
        std::fs::copy("/bin/sleep", &fake).unwrap();
        let mut child = std::process::Command::new(&fake).arg("60").spawn().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let r = stop_all(std::process::id());
        assert!(r.stopped.contains(&Kind::Ollama), "{r:?}");
        assert!(r.still_running.is_empty(), "{r:?}");
        assert!(child.wait().is_ok());
        let _ = std::fs::remove_dir_all(dir);
    }
}
