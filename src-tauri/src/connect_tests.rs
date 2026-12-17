use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::{fs, os::unix::fs::PermissionsExt};

/// Local stub service: answers each connection with the next canned response
/// and records the raw request (line, headers, body). Fake key only.
fn stub(responses: Vec<(u16, &'static str, &'static str)>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for (status, extra, body) in responses {
            let Ok((stream, _)) = listener.accept() else { return };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap_or(0);
                }
                head += &line;
            }
            let mut payload = vec![0; length];
            reader.read_exact(&mut payload).unwrap();
            log.lock().unwrap().push(head + &String::from_utf8_lossy(&payload));
            let mut out = stream;
            let _ = write!(
                out,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{extra}connection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (base, seen)
}

#[test]
fn addresses_require_https_except_on_this_mac() {
    assert!(endpoint("https://api.mistral.ai/v1/").is_ok_and(|u| u == "https://api.mistral.ai/v1"));
    assert!(endpoint("http://127.0.0.1:11434/v1").is_ok());
    assert!(endpoint("http://localhost:1234/v1").is_ok());
    assert!(endpoint("http://api.example.com/v1").is_err());
    assert!(endpoint("https://user:pass@api.example.com").is_err());
    assert!(endpoint("https://api.example.com/v1?key=x").is_err());
    assert!(endpoint("file:///etc/passwd").is_err());
}

#[test]
fn anthropic_format_lists_models_and_answers() {
    let (base, seen) = stub(vec![
        (200, "", r#"{"data":[{"id":"claude-opus-5-5"},{"id":"claude-haiku-5-5"}],"has_more":false}"#),
        (200, "", r#"{"content":[{"type":"thinking","thinking":""},{"type":"text","text":"OK"}],"stop_reason":"end_turn"}"#),
    ]);
    let conn = json!({ "kind": "anthropic", "baseUrl": base, "model": "claude-opus-5-5" });
    assert_eq!(models(&conn, Some("cle-fictive")).unwrap(), ["claude-haiku-5-5", "claude-opus-5-5"]);
    assert_eq!(ask(&conn, Some("cle-fictive")).unwrap(), "OK");
    let log = seen.lock().unwrap();
    assert!(log[0].starts_with("GET /v1/models?limit=100 "));
    assert!(log[1].starts_with("POST /v1/messages "));
    for req in log.iter() {
        let lower = req.to_ascii_lowercase();
        assert!(lower.contains("x-api-key: cle-fictive") && lower.contains("anthropic-version: 2026-10-21"));
        assert!(!lower.contains("authorization:"));
    }
    assert!(log[1].contains(TEST_PROMPT));
    assert!(models(&json!({ "kind": "anthropic", "baseUrl": base }), None).is_err());
}

#[test]
fn openai_compatible_format_and_local_server_without_key() {
    let (base, seen) = stub(vec![
        (200, "", r#"{"choices":[{"message":{"role":"assistant","content":" OK "}}]}"#),
        (200, "", r#"{"data":[{"id":"llama3.2"}]}"#),
    ]);
    let conn = json!({ "kind": "openai", "baseUrl": format!("{base}/v1"), "model": "gpt-test" });
    assert_eq!(ask(&conn, Some("cle-fictive")).unwrap(), "OK");
    assert_eq!(models(&conn, None).unwrap(), ["llama3.2"]);
    let log = seen.lock().unwrap();
    assert!(log[0].starts_with("POST /v1/chat/completions "));
    assert!(log[0].to_ascii_lowercase().contains("authorization: bearer cle-fictive"));
    assert!(!log[0].contains("max_tokens"));
    assert!(!log[1].to_ascii_lowercase().contains("authorization:"));
}

#[test]
fn errors_explain_without_leaking_the_key_and_redirects_are_refused() {
    let (base, seen) = stub(vec![
        (401, "", r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#),
        (302, "location: http://127.0.0.1:9/vol\r\n", "{}"),
    ]);
    let conn = json!({ "kind": "anthropic", "baseUrl": base, "model": "m" });
    let e = models(&conn, Some("sk-ant-secret-fictive")).unwrap_err();
    assert!(e.contains("401") && e.contains("clé refusée") && !e.contains("secret-fictive"), "{e}");
    assert!(models(&conn, Some("sk-ant-secret-fictive")).is_err());
    assert_eq!(seen.lock().unwrap().len(), 2, "no request after the redirect");
}

#[test]
fn saved_connections_hold_no_secret() {
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    let root = tempfile::tempdir().unwrap();
    let local = call(root.path(), "save", json!({ "kind": "openai", "label": "Ollama", "baseUrl": "http://127.0.0.1:11434/v1", "model": "llama3.2" })).unwrap();
    assert_eq!((local["hasKey"].as_bool(), local["local"].as_bool()), (Some(false), Some(true)));
    let remote = call(root.path(), "save", json!({ "kind": "openai", "label": "Mistral", "baseUrl": "https://api.mistral.ai/v1", "key": "cle-fictive-123" })).unwrap();
    assert_eq!(remote["hasKey"], true);
    let text = fs::read_to_string(root.path().join("connections.json")).unwrap();
    assert!(!text.contains("cle-fictive"));
    assert!(call(root.path(), "save", json!({ "kind": "anthropic", "label": "A", "baseUrl": "https://api.anthropic.com" })).is_err());
    assert!(call(root.path(), "save", json!({ "kind": "openai", "label": "X", "baseUrl": "https://x.dev", "key": "a b" })).is_err());
    // The stored key does not follow an address change without being typed again.
    let moved = json!({ "id": remote["id"], "kind": "openai", "label": "Mistral", "baseUrl": "https://ailleurs.example/v1" });
    assert!(call(root.path(), "save", moved).unwrap_err().contains("saisissez de nouveau"));
    call(root.path(), "remove", json!({ "id": local["id"] })).unwrap();
    assert_eq!(load(root.path()).unwrap().len(), 1);
}

#[test]
fn routing_orders_agents_and_keeps_private_work_local() {
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    let root = tempfile::tempdir().unwrap();
    let local = call(root.path(), "save", json!({ "kind": "openai", "label": "Ollama", "baseUrl": "http://127.0.0.1:11434/v1", "model": "m" })).unwrap();
    let remote = call(root.path(), "save", json!({ "kind": "openai", "label": "Mistral", "baseUrl": "https://api.mistral.ai/v1", "key": "cle-fictive" })).unwrap();
    let (l, r) = (local["id"].as_str().unwrap(), remote["id"].as_str().unwrap());
    let set = call(root.path(), "setRouting", json!({ "primary": "cli:claude", "verifier": "cli:codex", "fallback": [r, "cli:claude", l] })).unwrap();
    assert_eq!(set["privateLocalOnly"], true);
    // Primary first, then fallbacks, without duplicates.
    assert_eq!(route(root.path(), false).unwrap(), ["cli:claude", r, l]);
    // Private work: only the model on this Mac.
    assert_eq!(route(root.path(), true).unwrap(), [l]);
    call(root.path(), "setRouting", json!({ "privateLocalOnly": false })).unwrap();
    assert_eq!(route(root.path(), true).unwrap(), [l]);
    assert!(call(root.path(), "setRouting", json!({ "primary": "inconnu" })).is_err());
    // A removed connection drops out of the order.
    call(root.path(), "remove", json!({ "id": r })).unwrap();
    assert_eq!(route(root.path(), false).unwrap(), ["cli:claude", l]);
}

fn fake_cli(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn cli_tests_use_restricted_non_interactive_modes() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = [dir.path().to_path_buf()];
    // Answers only when the restricted flags are present.
    fake_cli(dir.path(), "claude", r#"case "$*" in
  *"--tools  --permission-mode dontAsk --no-session-persistence --strict-mcp-config"*) echo '{"type":"result","is_error":false,"result":"OK"}' ;;
  *) exit 2 ;;
esac"#);
    fake_cli(dir.path(), "codex", r#"case "$*" in
  "exec --json --sandbox read-only --skip-git-repo-check --ephemeral --ignore-user-config --ignore-rules -C "*)
    echo '{"type":"thread.started"}'; echo '{"type":"item.completed","item":{"type":"agent_message","text":"OK"}}' ;;
  *) exit 2 ;;
esac"#);
    assert_eq!(cli_test(cli("claude").unwrap(), &dirs).unwrap(), "OK");
    assert_eq!(cli_test(cli("codex").unwrap(), &dirs).unwrap(), "OK");
    fake_cli(dir.path(), "codex", r#"echo '{"type":"turn.failed","error":{"message":"Not signed in"}}'"#);
    assert!(!cli_test(cli("codex").unwrap(), &dirs).unwrap_err().contains("Not signed in"));
    fake_cli(dir.path(), "claude", "exit 1");
    assert!(cli_test(cli("claude").unwrap(), &dirs).unwrap_err().contains("Se connecter"));
    let empty = tempfile::tempdir().unwrap();
    assert!(cli_test(cli("claude").unwrap(), &[empty.path().to_path_buf()]).unwrap_err().contains("installez"));
}

#[test]
fn guided_help_requires_consent_and_a_current_private_route() {
    let (base, seen) = stub(vec![
        (200, "", r#"{"choices":[{"message":{"content":"[\"Question ?\",\"Piste\",\"Étape\"]"}}]}"#),
        (200, "", r#"{"choices":[]}"#),
    ]);
    let root = tempfile::tempdir().unwrap();
    let mut lib = crate::Library::open(root.path()).unwrap();
    let local = lib.call("ai.save", json!({"kind":"openai","label":"Test","model":"m","baseUrl":base})).unwrap();
    lib.call("ai.setRouting", json!({"primary":"cli:codex","fallback":[local["id"]]})).unwrap();
    let item = lib.call("save", json!({"kind":"exercise","title":"Exercice","content":"brouillon exclu",
        "meta":{"statement":"Consigne"}})).unwrap();
    let mut args = json!({"id":item["id"], "approach":"Essai", "private":false});
    let preview = lib.call("ai.preview", args.clone()).unwrap();
    assert_eq!(preview["targets"].as_array().unwrap().len(), 1);
    args["preview"] = preview;
    args["target"] = local["id"].clone();
    assert!(lib.call("ai.send", args.clone()).is_err());
    args["consent"] = json!(true);
    lib.author = "codex".into();
    assert!(lib.call("ai.send", args.clone()).is_err());
    lib.author = "user".into();
    let mut altered = args.clone();
    altered["target"] = json!("cli:codex");
    assert!(lib.call("ai.send", altered).is_err());
    assert!(seen.lock().unwrap().is_empty());
    let reply = lib.call("ai.send", args.clone()).unwrap();
    assert_eq!(reply["hints"], json!(["Question ?", "Piste", "Étape"]));
    let payload = seen.lock().unwrap()[0].clone();
    assert!(payload.contains("Consigne") && payload.contains("Essai") && !payload.contains("brouillon exclu"));
    assert!(lib.call("ai.send", args.clone()).unwrap_err().contains("indices"));
    lib.call("save", json!({"id":item["id"],"version":1,"title":"Modifié"})).unwrap();
    assert!(lib.call("ai.send", args).unwrap_err().contains("changé"));
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn task_choices_reach_each_cli_and_distinguish_reported_models() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let dirs = [root.to_owned()];
    fake_cli(root, "codex", r#"case "$*" in
      *'--model calcul -c model_reasoning_effort="high" -') echo '{"type":"item.completed","item":{"type":"agent_message","text":"OK"}}' ;;
      *) exit 2 ;;
    esac"#);
    fake_cli(root, "claude", r#"case "$*" in
      *'--model sonnet --effort medium') echo '{"result":"OK","modelUsage":{"modele-confirme":{}}}' ;;
      *) exit 2 ;;
    esac"#);
    for (name, scope, model, effort) in [
        ("codex","default","general","high"),
        ("codex","math","calcul",""),
        ("claude","review","sonnet","medium"),
    ] {
        call(root,"setRouting",json!({"choice":{"name":name,"scope":scope,"model":model,"effort":effort}})).unwrap();
    }
    call(root,"setRouting",json!({"primary":"cli:codex","verifier":"cli:claude"})).unwrap();
    let first = &recipients(root,false,"math",None).unwrap()[0];
    assert_eq!(cli_prompt(cli("codex").unwrap(), &dirs, TEST_PROMPT, first).unwrap(), ("OK".into(),None));
    assert_eq!(recipients(root,false,"writing",None).unwrap()[0]["model"], "general");
    let second = &recipients(root,false,"review",Some("cli:codex")).unwrap()[0];
    assert_eq!(cli_prompt(cli("claude").unwrap(), &dirs, TEST_PROMPT, second).unwrap().1.as_deref(), Some("modele-confirme"));
    assert!(recipients(root,true,"review",Some("cli:codex")).unwrap().is_empty());
    assert!(recipients(root,false,"review",Some("cli:claude")).unwrap().is_empty());
    call(root,"setRouting",json!({"primary":"cli:claude","verifier":"cli:codex"})).unwrap();
    assert_eq!(recipients(root,false,"review",Some("cli:claude")).unwrap()[0]["model"],"general");
    assert_eq!(model_choice::reported(&json!({"modelUsage":{"a":{},"b":{}}})),None);
}

#[test]
fn invalid_options_and_stale_consent_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let mut lib = crate::Library::open(root.path()).unwrap();
    for (name, scope, model, effort) in [
        ("codex","math","--flag",""), ("claude","review","a b",""),
        ("codex","profile","x","max"), ("unknown","math","x",""),
        ("codex","unknown","x",""),
    ] {
        assert!(lib.call("ai.setRouting",json!({"choice":{"name":name,"scope":scope,"model":model,"effort":effort}})).is_err());
    }
    lib.call("ai.setRouting",json!({"primary":"cli:codex","verifier":"cli:claude"})).unwrap();
    let item = lib.call("save",json!({"kind":"exercise","title":"Test","meta":{"private":false,"statement":"Comparer"}})).unwrap();
    let mut args = json!({"id":item["id"],"subject":"math","approach":"Observer"});
    let original = lib.call("ai.preview",args.clone()).unwrap();
    args["review"] = json!({"agentId":"cli:codex","original":original,"text":"Indice"});
    args["target"] = json!("cli:claude");
    args["preview"] = lib.call("ai.preview",args.clone()).unwrap();
    assert!(crate::tutor::Request::prepare(&lib,&args).is_err());
    args["consent"] = json!(true);
    assert!(crate::tutor::Request::prepare(&lib,&args).is_ok());
    lib.call("ai.setRouting",json!({"choice":{"name":"claude","scope":"review","model":"sonnet","effort":"high"}})).unwrap();
    assert!(crate::tutor::Request::prepare(&lib,&args).is_err());
    args["review"]["text"] = json!("Modifié");
    assert!(crate::tutor::Request::prepare(&lib,&args).is_err());
}
