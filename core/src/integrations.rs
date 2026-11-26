//! Koppelingen met Notion en Todoist, met een persoonlijke sleutel die de gebruiker zelf
//! aanmaakt. De sleutels worden versleuteld bewaard (vault). Er gaat alleen iets naar die
//! diensten als de gebruiker op de knop drukt.
use crate::{error::*, formats::clock, notes::Notes, profile::{labels, Lang, Profile}};
use serde_json::{json, Value};

pub const NOTION_VERSION: &str = "2022-06-28";
const NOTION: &str = "https://api.notion.com/v1";
const TODOIST: &str = "https://api.todoist.com/api/v1";
const MAX_TEXT: usize = 1900; // Notion: max 2000 tekens per tekstblok

/// Haalt het pagina-id uit een Notion-link of een los id.
pub fn notion_page_id(input: &str) -> Option<String> {
    let hex: String = input.trim().trim_end_matches('/').split(['?', '#']).next()?.chars().rev().filter(|c| c.is_ascii_hexdigit() || *c == '-').take(36).collect::<Vec<_>>().into_iter().rev().filter(|c| *c != '-').collect();
    let hex = if hex.len() >= 32 { hex[hex.len() - 32..].to_lowercase() } else { return None };
    Some(format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32]))
}

fn rich(text: &str) -> Value {
    json!([{ "type": "text", "text": { "content": text.chars().take(MAX_TEXT).collect::<String>() } }])
}
fn block(kind: &str, text: &str) -> Value {
    json!({ "object": "block", "type": kind, kind: { "rich_text": rich(text) } })
}
fn one_line(s: &str) -> String {
    s.replace("**", "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lange tekst in stukken van hoogstens MAX_TEXT tekens (Notion-limiet), op alinea's en zinnen.
fn paragraphs(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for line in text.replace('\r', "").lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if let Some(item) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("• ")) {
            out.push(block("bulleted_list_item", &one_line(item)));
            continue;
        }
        let chars: Vec<char> = one_line(l).chars().collect();
        for c in chars.chunks(MAX_TEXT) {
            out.push(block("paragraph", &c.iter().collect::<String>()));
        }
    }
    out
}

/// Notion-blokken voor de leerstof, in dezelfde volgorde als de PDF.
pub fn notion_blocks(n: &Notes, lang: Lang) -> Vec<Value> {
    let l = labels(Profile::parse(&n.profile), lang);
    let mut b = Vec::new();
    let h = |b: &mut Vec<Value>, t: &str| b.push(block("heading_2", t));
    if !n.summary.trim().is_empty() {
        h(&mut b, l.summary);
        b.extend(paragraphs(&n.summary));
    }
    if n.decisions.iter().any(|d| !d.trim().is_empty()) {
        h(&mut b, l.decisions);
        b.extend(n.decisions.iter().filter(|d| !d.trim().is_empty()).map(|d| block("bulleted_list_item", &one_line(d))));
    }
    if n.action_items.iter().any(|a| !a.task.trim().is_empty()) {
        h(&mut b, l.action_items);
        for a in n.action_items.iter().filter(|a| !a.task.trim().is_empty()) {
            let extra: Vec<&str> = [a.owner.trim(), a.deadline.trim()].into_iter().filter(|x| !x.is_empty()).collect();
            let text = if extra.is_empty() { one_line(&a.task) } else { format!("{} ({})", one_line(&a.task), extra.join(", ")) };
            b.push(json!({ "object": "block", "type": "to_do", "to_do": { "rich_text": rich(&text), "checked": false } }));
        }
    }
    if n.key_terms.iter().any(|k| !k.term.trim().is_empty()) {
        h(&mut b, l.key_terms);
        for k in n.key_terms.iter().filter(|k| !k.term.trim().is_empty()) {
            b.push(json!({ "object": "block", "type": "bulleted_list_item", "bulleted_list_item": { "rich_text": [
                { "type": "text", "text": { "content": one_line(&k.term).chars().take(200).collect::<String>() }, "annotations": { "bold": true } },
                { "type": "text", "text": { "content": format!(": {}", one_line(&k.explanation)).chars().take(MAX_TEXT).collect::<String>() } }
            ] } }));
        }
    }
    for s in &n.sections {
        if s.heading.trim().is_empty() && s.content.trim().is_empty() {
            continue;
        }
        h(&mut b, &one_line(&s.heading));
        b.extend(paragraphs(&s.content));
    }
    if n.own_notes.iter().any(|o| !o.text.trim().is_empty()) {
        h(&mut b, l.own_notes);
        for o in n.own_notes.iter().filter(|o| !o.text.trim().is_empty()) {
            let t = match o.at_ms { Some(at) => format!("{} {}", clock(at), one_line(&o.text)), None => one_line(&o.text) };
            b.push(block("bulleted_list_item", &t));
        }
    }
    if n.highlights.iter().any(|x| !x.text.trim().is_empty()) {
        h(&mut b, l.highlights);
        b.extend(n.highlights.iter().map(|x| block("quote", &format!("{} {}", clock(x.at_ms), one_line(&x.text)))));
    }
    if n.quotes.iter().any(|q| !q.quote.trim().is_empty()) {
        h(&mut b, l.quotes);
        b.extend(n.quotes.iter().filter(|q| !q.quote.trim().is_empty()).map(|q| block("quote", &if q.context.trim().is_empty() { one_line(&q.quote) } else { format!("{} — {}", one_line(&q.quote), one_line(&q.context)) })));
    }
    if n.questions.iter().any(|q| !q.question.trim().is_empty()) {
        h(&mut b, l.questions);
        for q in n.questions.iter().filter(|q| !q.question.trim().is_empty()) {
            // Antwoord ingeklapt, zodat je jezelf kunt testen.
            b.push(json!({ "object": "block", "type": "toggle", "toggle": { "rich_text": rich(&one_line(&q.question)), "children": [block("paragraph", &one_line(&q.answer))] } }));
        }
    }
    if n.unclear.iter().any(|u| !u.trim().is_empty()) {
        h(&mut b, l.unclear);
        b.extend(n.unclear.iter().filter(|u| !u.trim().is_empty()).map(|u| block("bulleted_list_item", &one_line(u))));
    }
    b.push(json!({ "object": "block", "type": "paragraph", "paragraph": { "rich_text": [{ "type": "text", "text": { "content": format!("{} · {}", l.made_with, l.disclaimer) }, "annotations": { "italic": true, "color": "gray" } }] } }));
    b
}

fn check(resp: reqwest::Response, service: &str) -> impl std::future::Future<Output = Result<Value>> + '_ {
    async move {
        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or(json!({}));
        if status.is_success() {
            return Ok(body);
        }
        let msg = body.get("message").and_then(|m| m.as_str()).unwrap_or("").to_string();
        // Vaste zinnen (geen format!), zodat de app ze kan vertalen.
        let notion = service == "Notion";
        Err(Error::Msg(match status.as_u16() {
            401 if notion => "Notion: de sleutel is ongeldig of ingetrokken.".into(),
            401 => "Todoist: de sleutel is ongeldig of ingetrokken.".into(),
            403 | 404 if notion => "Notion: geen toegang tot die pagina. Open de pagina in Notion, kies ••• → Connections en voeg je integratie toe.".into(),
            429 if notion => "Notion: te veel verzoeken, probeer zo opnieuw.".into(),
            429 => "Todoist: te veel verzoeken, probeer zo opnieuw.".into(),
            _ => format!("{service} gaf een fout ({status}). {msg}"),
        }))
    }
}

/// Controleert of de Notion-sleutel toegang heeft tot de pagina.
pub async fn notion_check(c: &reqwest::Client, token: &str, page_id: &str) -> Result<()> {
    let r = c.get(format!("{NOTION}/pages/{page_id}")).bearer_auth(token).header("Notion-Version", NOTION_VERSION).send().await.map_err(|_| Error::Msg("Notion is niet bereikbaar. Ben je online?".into()))?;
    check(r, "Notion").await.map(|_| ())
}

/// Maakt een nieuwe pagina onder `parent` met de leerstof. Geeft de link terug.
pub async fn notion_export(c: &reqwest::Client, token: &str, parent: &str, title: &str, blocks: Vec<Value>) -> Result<String> {
    let mut chunks = blocks.chunks(100);
    let first: Vec<Value> = chunks.next().map(|c| c.to_vec()).unwrap_or_default();
    let body = json!({
        "parent": { "page_id": parent },
        "properties": { "title": { "title": rich(title) } },
        "children": first,
    });
    let r = c.post(format!("{NOTION}/pages")).bearer_auth(token).header("Notion-Version", NOTION_VERSION).json(&body).send().await.map_err(|_| Error::Msg("Notion is niet bereikbaar. Ben je online?".into()))?;
    let page = check(r, "Notion").await?;
    let id = page.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    for rest in chunks {
        let r = c
            .patch(format!("{NOTION}/blocks/{id}/children"))
            .bearer_auth(token)
            .header("Notion-Version", NOTION_VERSION)
            .json(&json!({ "children": rest }))
            .send()
            .await
            .map_err(|_| Error::Msg("Notion is niet bereikbaar. Ben je online?".into()))?;
        check(r, "Notion").await?;
    }
    Ok(page.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string())
}

pub async fn todoist_check(c: &reqwest::Client, token: &str) -> Result<()> {
    let r = c.get(format!("{TODOIST}/projects")).bearer_auth(token).send().await.map_err(|_| Error::Msg("Todoist is niet bereikbaar. Ben je online?".into()))?;
    check(r, "Todoist").await.map(|_| ())
}

/// Taken voor Todoist: de actiepunten, of anders één taak om de leerstof te herhalen.
pub fn todoist_tasks(n: &Notes, title: &str, lang: Lang) -> Vec<Value> {
    let l = labels(Profile::Student, lang);
    let from = match lang {
        Lang::Nl => "Uit",
        Lang::En => "From",
        Lang::Fr => "Source",
        Lang::De => "Aus",
        Lang::Ar => "من",
    };
    let actions: Vec<Value> = n
        .action_items
        .iter()
        .filter(|a| !a.task.trim().is_empty())
        .map(|a| {
            let mut desc = format!("{from}: {title}");
            if !a.owner.trim().is_empty() {
                desc.push_str(&format!(" · {}: {}", l.col_owner, a.owner.trim()));
            }
            let mut t = json!({ "content": one_line(&a.task).chars().take(500).collect::<String>(), "description": desc, "labels": ["observer"] });
            if !a.deadline.trim().is_empty() {
                // Todoist begrijpt natuurlijke taal ("vrijdag", "3 december"); lukt het niet, dan staat het in de beschrijving.
                t["description"] = json!(format!("{desc} · {}: {}", l.col_deadline, a.deadline.trim()));
            }
            t
        })
        .collect();
    if !actions.is_empty() {
        return actions;
    }
    // Todoist kent geen Arabisch voor datums: daar "tomorrow" in het Engels.
    let (content, due, due_lang) = match lang {
        Lang::Nl => (format!("Leerstof herhalen: {title}"), "morgen", "nl"),
        Lang::En => (format!("Review notes: {title}"), "tomorrow", "en"),
        Lang::Fr => (format!("Réviser : {title}"), "demain", "fr"),
        Lang::De => (format!("Wiederholen: {title}"), "morgen", "de"),
        Lang::Ar => (format!("مراجعة: {title}"), "tomorrow", "en"),
    };
    vec![json!({
        "content": content,
        "description": l.made_with,
        "due_string": due,
        "due_lang": due_lang,
        "labels": ["observer"],
    })]
}

pub async fn todoist_export(c: &reqwest::Client, token: &str, tasks: Vec<Value>) -> Result<usize> {
    let mut n = 0;
    for t in tasks.into_iter().take(50) {
        let r = c.post(format!("{TODOIST}/tasks")).bearer_auth(token).json(&t).send().await.map_err(|_| Error::Msg("Todoist is niet bereikbaar. Ben je online?".into()))?;
        check(r, "Todoist").await?;
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    #[test]
    fn page_ids_from_links() {
        let want = Some("1a2b3c4d-5e6f-7a8b-9c0d-1e2f3a4b5c6d".to_string());
        assert_eq!(notion_page_id("https://www.notion.so/ilias/Lessen-1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d?pvs=4"), want);
        assert_eq!(notion_page_id("1a2b3c4d-5e6f-7a8b-9c0d-1e2f3a4b5c6d"), want);
        assert_eq!(notion_page_id("https://notion.so/Lessen-1A2B3C4D5E6F7A8B9C0D1E2F3A4B5C6D"), want);
        assert_eq!(notion_page_id("geen id"), None);
    }

    #[test]
    fn blocks_cover_content_and_respect_limits() {
        let n = Notes {
            profile: "employee".into(),
            summary: format!("Kort.\n- punt\n{}", "x".repeat(4500)),
            action_items: vec![ActionItem { task: "Demo".into(), owner: "Sara".into(), deadline: "vrijdag".into() }],
            questions: vec![Question { question: "Wat?".into(), answer: "Dat.".into() }],
            ..Default::default()
        };
        let b = notion_blocks(&n, Lang::Nl);
        let s = serde_json::to_string(&b).unwrap();
        assert!(s.contains("\"to_do\"") && s.contains("Demo (Sara, vrijdag)"));
        assert!(s.contains("\"toggle\"") && s.contains("Dat."));
        assert!(s.contains("Gemaakt met Observer"));
        for blk in &b {
            for part in blk.to_string().split("\"content\":\"").skip(1) {
                assert!(part.split('"').next().unwrap().chars().count() <= MAX_TEXT);
            }
        }
        assert!(b.iter().filter(|x| x["type"] == "paragraph").count() >= 4, "lange tekst wordt opgesplitst");
    }

    #[test]
    fn todoist_tasks_from_actions_or_review() {
        let n = Notes { action_items: vec![ActionItem { task: "Verslag".into(), owner: "".into(), deadline: "3 december".into() }], ..Default::default() };
        let t = todoist_tasks(&n, "Teamoverleg", Lang::Nl);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0]["content"], "Verslag");
        assert!(t[0]["description"].as_str().unwrap().contains("Deadline: 3 december"));
        let r = todoist_tasks(&Notes::default(), "Netwerken", Lang::En);
        assert_eq!(r[0]["content"], "Review notes: Netwerken");
        assert_eq!(r[0]["due_string"], "tomorrow");
    }
}
