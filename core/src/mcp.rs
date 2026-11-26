//! Observer als MCP-server (Model Context Protocol), zodat bv. Claude Desktop je lessen kan
//! doorzoeken. Alleen lezen, alleen lokaal via stdin/stdout (geen netwerkpoort), en alleen als
//! de gebruiker het in de instellingen aanzet.
use serde_json::{json, Value};

pub const PROTOCOL: &str = "2025-06-18";

/// Waar de gegevens vandaan komen (in de app: de versleutelde bibliotheek).
pub trait Source {
    fn list(&self, subject: Option<&str>) -> Value;
    fn search(&self, query: &str) -> Value;
    fn get(&self, id: &str, transcript: bool) -> Option<Value>;
    fn subjects(&self) -> Value;
}

fn tools() -> Value {
    json!([
        { "name": "list_lessons", "description": "Lijst van opgenomen lessen/opnames (id, titel, vak, datum). Optioneel filteren op vak.",
          "inputSchema": { "type": "object", "properties": { "subject": { "type": "string", "description": "Vak, bv. Netwerken" } } },
          "annotations": { "readOnlyHint": true } },
        { "name": "list_subjects", "description": "Alle vakken met het aantal lessen.",
          "inputSchema": { "type": "object", "properties": {} }, "annotations": { "readOnlyHint": true } },
        { "name": "search_lessons", "description": "Zoekt in titels, leerstof, transcripten en eigen notities. Geeft fragmenten met les-id en tijdstip.",
          "inputSchema": { "type": "object", "properties": { "query": { "type": "string" } }, "required": ["query"] },
          "annotations": { "readOnlyHint": true } },
        { "name": "get_lesson", "description": "De uitgewerkte leerstof van één les (samenvatting, begrippen, onderwerpen, vragen). Met transcript=true ook het volledige transcript.",
          "inputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "transcript": { "type": "boolean" } }, "required": ["id"] },
          "annotations": { "readOnlyHint": true } }
    ])
}

fn ok(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}
fn err(id: &Value, code: i64, msg: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } })
}
fn text(v: &Value) -> Value {
    json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(v).unwrap_or_default() }] })
}

/// Verwerkt één JSON-RPC-bericht. `None` voor meldingen (zonder antwoord).
pub fn handle(src: &dyn Source, msg: &Value, version: &str) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let id = match id {
        Some(id) => id,
        None => return None, // melding, bv. notifications/initialized
    };
    let params = msg.get("params").cloned().unwrap_or(json!({}));
    Some(match method {
        "initialize" => ok(&id, json!({
            "protocolVersion": params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "observer", "title": "Observer", "version": version },
            "instructions": "Lessen en opnames van de gebruiker uit Observer (lokaal). Alleen lezen."
        })),
        "ping" => ok(&id, json!({})),
        "tools/list" => ok(&id, json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let a = params.get("arguments").cloned().unwrap_or(json!({}));
            let s = |k: &str| a.get(k).and_then(|v| v.as_str()).map(str::to_string);
            match name {
                "list_lessons" => ok(&id, text(&src.list(s("subject").as_deref()))),
                "list_subjects" => ok(&id, text(&src.subjects())),
                "search_lessons" => match s("query") {
                    Some(q) if !q.trim().is_empty() => ok(&id, text(&src.search(&q))),
                    _ => err(&id, -32602, "query ontbreekt"),
                },
                "get_lesson" => match s("id").and_then(|i| src.get(&i, a.get("transcript").and_then(|v| v.as_bool()).unwrap_or(false))) {
                    Some(v) => ok(&id, text(&v)),
                    None => ok(&id, json!({ "content": [{ "type": "text", "text": "Les niet gevonden." }], "isError": true })),
                },
                _ => err(&id, -32602, "onbekende tool"),
            }
        }
        _ => err(&id, -32601, "methode niet ondersteund"),
    })
}

/// Leest regels JSON van `input` en schrijft antwoorden naar `output` tot het einde.
pub fn serve(src: &dyn Source, input: impl std::io::BufRead, mut output: impl std::io::Write, version: &str) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() || line.len() > 1_000_000 {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(src, &msg, version),
            Err(_) => Some(err(&Value::Null, -32700, "ongeldige JSON")),
        };
        if let Some(r) = reply {
            writeln!(output, "{}", r)?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;
    impl Source for Fake {
        fn list(&self, subject: Option<&str>) -> Value { json!([{ "id": "a1", "subject": subject }]) }
        fn search(&self, q: &str) -> Value { json!([{ "q": q }]) }
        fn get(&self, id: &str, t: bool) -> Option<Value> { (id == "a1").then(|| json!({ "id": id, "transcript": t })) }
        fn subjects(&self) -> Value { json!([]) }
    }

    #[test]
    fn full_session() {
        let input = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_lesson","arguments":{"id":"a1","transcript":true}}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_lesson","arguments":{"id":"zz"}}}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"rm_rf","arguments":{}}}"#,
            "geen json",
        ]
        .join("\n");
        let mut out = Vec::new();
        serve(&Fake, input.as_bytes(), &mut out, "0.1.0").unwrap();
        let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.len(), 6, "melding krijgt geen antwoord");
        assert_eq!(lines[0]["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(lines[1]["result"]["tools"].as_array().unwrap().len(), 4);
        assert!(lines[2]["result"]["content"][0]["text"].as_str().unwrap().contains("\"transcript\": true"));
        assert_eq!(lines[3]["result"]["isError"], true);
        assert_eq!(lines[4]["error"]["code"], -32602);
        assert_eq!(lines[5]["error"]["code"], -32700);
    }
}
