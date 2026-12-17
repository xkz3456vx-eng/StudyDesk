//! Connexions aux IA : CLI officielles (Claude Code, Codex), clés API et modèles locaux.
//! Les clés vont dans le Trousseau macOS et nulle part ailleurs : ce module ne les
//! renvoie jamais à l'interface, ne les écrit dans aucun fichier et ne les journalise pas.
#[path = "model_choice.rs"]
mod model_choice;
type Answer = (String, Option<String>);
use crate::providers;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{env, fs};
use uuid::Uuid;

type Result<T> = std::result::Result<T, String>;
const SERVICE: &str = "fr.studydesk.app.ai";
const ANTHROPIC_VERSION: &str = "2026-10-21";
/// The only text a connection test ever sends: no school content.
pub const TEST_PROMPT: &str = "Réponds uniquement par le mot OK.";
const CLI_TIMEOUT: Duration = Duration::from_secs(120);

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn str_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

// ---------- Connexions enregistrées (sans secret) ----------

fn config_file(root: &Path) -> PathBuf {
    root.join("connections.json")
}

fn load(root: &Path) -> Result<Vec<Value>> {
    match fs::read(config_file(root)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "Fichier des connexions illisible.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(err(e)),
    }
}

fn store(root: &Path, list: &[Value]) -> Result<()> {
    fs::create_dir_all(root).map_err(err)?;
    let tmp = root.join(format!(".connections.{}.tmp", Uuid::new_v4()));
    fs::write(&tmp, serde_json::to_vec_pretty(list).map_err(err)?).map_err(err)?;
    fs::rename(tmp, config_file(root)).map_err(err)
}

/// Last real test of each CLI: { "claude": { ok, at, ms }, ... }. No reply text kept.
fn cli_tests(root: &Path) -> Value {
    fs::read(root.join("cli-tests.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

fn find(list: &[Value], args: &Value) -> Result<Value> {
    let id = str_of(args, "id");
    list.iter().find(|c| str_of(c, "id") == id).cloned().ok_or_else(|| "Connexion introuvable.".into())
}

// ---------- Trousseau ----------

fn secret_entry(id: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, id).map_err(|_| "Trousseau macOS indisponible.".into())
}

fn secret(conn: &Value) -> Result<Option<String>> {
    if conn["hasKey"] != true {
        return Ok(None);
    }
    match secret_entry(str_of(conn, "id"))?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Err("Clé absente du Trousseau : enregistrez-la de nouveau.".into()),
        Err(_) => Err("Accès au Trousseau refusé ou impossible.".into()),
    }
}

// ---------- HTTP ----------

/// https only, except a server on this Mac. No credentials, query or fragment in the URL.
pub fn endpoint(base: &str) -> Result<String> {
    let url = url::Url::parse(base.trim()).map_err(|_| "Adresse invalide.")?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || (url.scheme() == "http" && local)) {
        return Err("L’adresse doit commencer par https:// (http:// seulement pour un serveur sur ce Mac).".into());
    }
    if !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() {
        return Err("L’adresse ne doit contenir ni identifiant, ni paramètre.".into());
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn is_local(base: &str) -> bool {
    url::Url::parse(base).is_ok_and(|u| matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")))
}

fn agent(timeout: Duration, local: bool) -> ureq::Agent {
    // No redirects: an API key must never follow a redirect to another host.
    let builder = ureq::Agent::config_builder();
    let builder = if local { builder.proxy(None) } else { builder };
    builder
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .into()
}

/// One request to a connection. `kind` is "anthropic" (Messages API) or
/// "openai" (any OpenAI-compatible service, local servers included).
fn request(conn: &Value, key: Option<&str>, path: &str, body: Option<Value>, timeout: Duration) -> Result<Value> {
    let url = format!("{}{path}", endpoint(str_of(conn, "baseUrl"))?);
    let http = agent(timeout, is_local(&url));
    let auth = match (str_of(conn, "kind"), key) {
        ("anthropic", Some(k)) => vec![("x-api-key", k.to_owned()), ("anthropic-version", ANTHROPIC_VERSION.to_owned())],
        ("anthropic", None) => return Err("Une clé API Anthropic est nécessaire.".into()),
        (_, Some(k)) => vec![("authorization", format!("Bearer {k}"))],
        _ => vec![],
    };
    let sent = match body {
        Some(b) => {
            let mut req = http.post(&url).header("accept", "application/json");
            for (h, v) in &auth {
                req = req.header(*h, v);
            }
            req.send_json(b)
        }
        None => {
            let mut req = http.get(&url).header("accept", "application/json");
            for (h, v) in &auth {
                req = req.header(*h, v);
            }
            req.call()
        }
    };
    let mut resp = sent.map_err(|e| match e {
        ureq::Error::Timeout(_) => "Délai dépassé : le service ne répond pas.".to_owned(),
        ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => "Service injoignable : vérifiez l’adresse et la connexion.".to_owned(),
        _ => "Échec de la connexion au service.".to_owned(),
    })?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().with_config().limit(2_000_000).read_to_string().map_err(|_| "Réponse illisible ou trop volumineuse.")?;
    let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let hint = match status {
            401 | 403 => "clé refusée ou sans les droits nécessaires",
            404 => "adresse ou modèle introuvable",
            429 => "limite d’utilisation atteinte",
            _ => "erreur du service",
        };
        return Err(format!("Erreur {status} ({hint})."));
    }
    if json.is_null() {
        return Err("Réponse inattendue du service.".into());
    }
    Ok(json)
}

pub fn models(conn: &Value, key: Option<&str>) -> Result<Vec<String>> {
    let path = if str_of(conn, "kind") == "anthropic" { "/v1/models?limit=100" } else { "/models" };
    let json = request(conn, key, path, None, Duration::from_secs(15))?;
    let mut ids: Vec<String> = json["data"]
        .as_array()
        .ok_or("Liste de modèles absente de la réponse.")?
        .iter()
        .filter_map(|m| m["id"].as_str().map(str::to_owned))
        .collect();
    ids.sort();
    Ok(ids)
}

/// Sends TEST_PROMPT and returns the reply.
#[cfg(test)]
pub fn ask(conn: &Value, key: Option<&str>) -> Result<String> {
    ask_prompt(conn, key, TEST_PROMPT).map(|a| a.0)
}

fn ask_prompt(conn: &Value, key: Option<&str>, prompt: &str) -> Result<Answer> {
    let model = str_of(conn, "model");
    if model.is_empty() {
        return Err("Choisissez d’abord un modèle.".into());
    }
    let message = json!([{ "role": "user", "content": prompt }]);
    if str_of(conn, "kind") == "anthropic" {
        // Room for thinking on models where it is always on.
        let json = request(conn, key, "/v1/messages", Some(json!({ "model": model, "max_tokens": 4096, "messages": message })), Duration::from_secs(90))?;
        if json["stop_reason"] == "refusal" {
            return Err("Le modèle a refusé la requête.".into());
        }
        let text: String = json["content"].as_array().into_iter().flatten().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
        Ok((text.trim().to_owned(), model_choice::reported(&json)))
    } else {
        // No token limit: recent OpenAI models reject max_tokens, the reply is short anyway.
        let json = request(conn, key, "/chat/completions", Some(json!({ "model": model, "messages": message })), Duration::from_secs(90))?;
        Ok((json["choices"][0]["message"]["content"].as_str().unwrap_or_default().trim().to_owned(), model_choice::reported(&json)))
    }
}

/// Ollama (11434) and LM Studio (1234) expose an OpenAI-compatible server on this Mac.
fn local_servers() -> Vec<Value> {
    [("Ollama", "http://127.0.0.1:11434/v1"), ("LM Studio", "http://127.0.0.1:1234/v1")]
        .iter()
        .map(|(name, base)| {
            let probe = json!({ "kind": "openai", "baseUrl": base });
            let found = request(&probe, None, "/models", None, Duration::from_millis(800));
            let models: Vec<String> = found
                .as_ref()
                .ok()
                .and_then(|j| j["data"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|m| m["id"].as_str().map(str::to_owned))
                .collect();
            json!({ "name": name, "baseUrl": base, "running": found.is_ok(), "models": models })
        })
        .collect()
}

// ---------- CLI officielles ----------

pub(crate) struct Cli {
    name: &'static str,
    binary: &'static str,
    config: &'static str,
    login: &'static [&'static str],
    docs: &'static str,
}

const CLIS: [Cli; 2] = [
    Cli { name: "claude", binary: "claude", config: "CLAUDE_CONFIG_DIR", login: &["auth", "login"], docs: "https://code.claude.com/docs/fr/setup" },
    Cli { name: "codex", binary: "codex", config: "CODEX_HOME", login: &["login"], docs: "https://developers.openai.com/codex/cli/" },
];

fn cli(name: &str) -> Result<&'static Cli> {
    CLIS.iter().find(|c| c.name == name).ok_or_else(|| "CLI inconnue.".into())
}

fn locate(c: &Cli, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(c.binary)).find(|p| providers::executable(p))
}

/// One non-interactive request through the official CLI: fixed prompt, empty
/// working folder, no tools, read-only sandbox, no saved session, minimal env.
#[cfg(test)]
fn cli_test(c: &Cli, dirs: &[PathBuf]) -> Result<String> {
    cli_prompt(c, dirs, TEST_PROMPT, &json!({"model":"","effort":""})).map(|a| a.0)
}

fn cli_prompt(c: &Cli, dirs: &[PathBuf], prompt: &str, choice: &Value) -> Result<Answer> {
    let bin = locate(c, dirs).ok_or("CLI introuvable : installez-la d’abord.")?;
    let cwd = tempfile::tempdir().map_err(err)?;
    let mut cmd = Command::new(bin);
    if c.name == "claude" {
        cmd.args([
            "-p", "--output-format", "json", "--tools", "", "--permission-mode", "dontAsk",
            "--no-session-persistence", "--strict-mcp-config",
        ]);
    } else {
        cmd.args(["exec", "--json", "--sandbox", "read-only", "--skip-git-repo-check", "--ephemeral", "--ignore-user-config", "--ignore-rules", "-C"])
            .arg(cwd.path());
    }
    model_choice::apply(&mut cmd, c.name, choice)?;
    if c.name == "codex" { cmd.arg("-"); }
    cmd.current_dir(cwd.path()).env_clear().env("PATH", env::join_paths(dirs).map_err(err)?).env("TMPDIR", cwd.path());
    for key in ["HOME", "USER", "LOGNAME", "LANG", c.config] {
        if let Some(v) = env::var_os(key) {
            cmd.env(key, v);
        }
    }
    let out = providers::run_input(&mut cmd, CLI_TIMEOUT, Some(prompt)).map_err(|e| match e.kind() {
        std::io::ErrorKind::TimedOut => "Délai dépassé (2 minutes).".to_owned(),
        _ => "La CLI a échoué : vérifiez que vous êtes connecté (bouton « Se connecter »).".to_owned(),
    })?;
    let mut reported = None;
    let reply = if c.name == "claude" {
        let v: Value = serde_json::from_str(out.trim()).map_err(|_| "Réponse de Claude Code illisible.")?;
        if v["is_error"] == true {
            return Err("Claude Code a refusé la demande.".into());
        }
        reported = model_choice::reported(&v);
        str_of(&v, "result").to_owned()
    } else {
        // JSONL events: keep the last agent message, report a failed turn.
        let mut reply = String::new();
        for line in out.lines() {
            let v: Value = serde_json::from_str(line).unwrap_or(Value::Null);
            if let Some(model) = model_choice::reported(&v) { reported = Some(model); }
            if v["item"]["type"] == "agent_message" {
                reply = str_of(&v["item"], "text").to_owned();
            }
            if matches!(str_of(&v, "type"), "turn.failed" | "error") {
                return Err("Codex a échoué. Vérifiez la connexion et les limites d’utilisation.".into());
            }
        }
        reply
    };
    if reply.trim().is_empty() {
        return Err("La CLI n’a renvoyé aucune réponse.".into());
    }
    Ok((reply.trim().to_owned(), reported))
}

/// Opens Terminal on the official sign-in command: the student signs in there,
/// StudyDesk never sees a password or a token.
fn cli_login(c: &Cli, dirs: &[PathBuf]) -> Result<Value> {
    let bin = locate(c, dirs).ok_or("CLI introuvable : installez-la d’abord.")?;
    let quote = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
    let mut line = quote(&bin.to_string_lossy());
    for a in c.login {
        line += &format!(" {a}");
    }
    let script = env::temp_dir().join(format!("studydesk-connexion-{}.command", Uuid::new_v4()));
    fs::write(
        &script,
        format!("#!/bin/zsh\nrm -f \"$0\"\necho 'Connexion officielle. Suivez les instructions, puis revenez dans StudyDesk et cliquez sur « Vérifier ».'\n{line}\n"),
    )
    .map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).map_err(err)?;
    }
    Command::new("/usr/bin/open").args(["-a", "Terminal"]).arg(&script).status().map_err(err)?;
    Ok(json!(true))
}

fn open_page(target: &str) -> Result<Value> {
    let url = match target {
        "claude" | "codex" => cli(target)?.docs,
        "ollama" => "https://ollama.com/download",
        "lmstudio" => "https://lmstudio.ai",
        _ => return Err("Page inconnue.".into()),
    };
    Command::new("/usr/bin/open").arg(url).status().map_err(err)?;
    Ok(json!(true))
}

// ---------- Choix de l'agent ----------
// Agents: "cli:claude", "cli:codex" or a saved connection id.

fn routing(root: &Path) -> Value {
    let mut r = fs::read(root.join("routing.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    r["privateLocalOnly"] = json!(true);
    r
}

fn agent_exists(root: &Path, id: &str) -> Result<bool> {
    Ok(matches!(id, "cli:claude" | "cli:codex") || load(root)?.iter().any(|c| str_of(c, "id") == id))
}

fn is_local_agent(root: &Path, id: &str) -> Result<bool> {
    Ok(load(root)?.iter().any(|c| str_of(c, "id") == id && is_local(str_of(c, "baseUrl"))))
}

/// Agents to try, in order, for a task. Automatic routing: the next one is used
/// when the previous fails or hits its usage limit. Private work stays local.
pub fn route(root: &Path, private: bool) -> Result<Vec<String>> {
    let r = routing(root);
    let mut order: Vec<String> = Vec::new();
    for id in std::iter::once(&r["primary"]).chain(r["fallback"].as_array().into_iter().flatten()) {
        if let Some(id) = id.as_str().filter(|s| !s.is_empty())
            && !order.iter().any(|o| o == id)
            && agent_exists(root, id)?
            && (!private || is_local_agent(root, id)?)
        {
            order.push(id.to_owned());
        }
    }
    Ok(order)
}

// ---------- Opérations ----------

pub fn call(root: &Path, op: &str, args: Value) -> Result<Value> {
    let dirs = providers::search_paths();
    match op {
        "status" => {
            let cli: Vec<Value> = providers::diagnose()
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .zip(CLIS.iter())
                .map(|(mut d, c)| {
                    d["id"] = json!(c.name);
                    d["installed"] = json!(locate(c, &dirs).is_some());
                    // A real answer proves the sign-in better than `auth status`,
                    // which misses some sign-in methods.
                    let last = cli_tests(root)[c.name].clone();
                    if last["choice"] == model_choice::resolved(&routing(root), c.name, "default").unwrap_or_default() {
                        d["lastTest"] = last;
                    }
                    d
                })
                .collect();
            Ok(json!({ "cli": cli, "connections": load(root)?, "local": local_servers(), "testPrompt": TEST_PROMPT, "routing": routing(root) }))
        }
        "cliTest" => {
            let c = cli(str_of(&args, "name"))?;
            let started = Instant::now();
            let choice = model_choice::resolved(&routing(root), c.name, "default")?;
            let outcome = cli_prompt(c, &dirs, TEST_PROMPT, &choice);
            let ms = started.elapsed().as_millis() as u64;
            let mut tests = cli_tests(root);
            tests[c.name] = json!({ "choice":choice, "ok": outcome.is_ok(), "at": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), "ms": ms });
            fs::create_dir_all(root).map_err(err)?;
            fs::write(root.join("cli-tests.json"), tests.to_string()).map_err(err)?;
            outcome.map(|(reply, model)| json!({ "reply": reply.chars().take(200).collect::<String>(), "reported":model, "ms": ms }))
        }
        "cliLogin" => cli_login(cli(str_of(&args, "name"))?, &dirs),
        "setRouting" => {
            let mut r = routing(root);
            if let Some(choice) = args.get("choice") {
                let name = str_of(choice, "name");
                let scope = model_choice::scope(str_of(choice, "scope"))?;
                r["models"][name][scope] = model_choice::validate(name, choice)?;
            }
            for key in ["primary", "verifier"] {
                if let Some(v) = args.get(key) {
                    let id = v.as_str().unwrap_or_default();
                    if !id.is_empty() && !agent_exists(root, id)? {
                        return Err("Agent inconnu.".into());
                    }
                    r[key] = json!(id);
                }
            }
            if let Some(list) = args.get("fallback") {
                let list = list.as_array().ok_or("Ordre de secours invalide.")?;
                for id in list {
                    if !agent_exists(root, id.as_str().unwrap_or_default())? {
                        return Err("Agent inconnu dans l’ordre de secours.".into());
                    }
                }
                r["fallback"] = json!(list);
            }
            fs::create_dir_all(root).map_err(err)?;
            fs::write(root.join("routing.json"), r.to_string()).map_err(err)?;
            Ok(r)
        }
        "route" => Ok(json!(route(root, args["private"].as_bool().unwrap_or(true))?)),
        "open" => open_page(str_of(&args, "target")),
        "save" => {
            let mut list = load(root)?;
            let kind = str_of(&args, "kind");
            if !matches!(kind, "anthropic" | "openai") {
                return Err("Format d’API inconnu.".into());
            }
            let label = str_of(&args, "label").trim();
            if label.is_empty() || label.chars().count() > 80 {
                return Err("Donnez un nom de 1 à 80 caractères.".into());
            }
            let base = endpoint(str_of(&args, "baseUrl"))?;
            let model = str_of(&args, "model").trim();
            if model.chars().count() > 200 || model.contains(char::is_whitespace) {
                return Err("Nom de modèle invalide.".into());
            }
            let existing = args.get("id").and_then(|_| find(&list, &args).ok());
            let id = existing.as_ref().map_or_else(|| Uuid::new_v4().to_string(), |c| str_of(c, "id").to_owned());
            let mut has_key = existing.as_ref().is_some_and(|c| c["hasKey"] == true);
            let new_key = args["key"].as_str().map(str::trim).filter(|k| !k.is_empty());
            // A stored key never follows a changed address: it must be typed again.
            if has_key && new_key.is_none() && existing.as_ref().is_some_and(|c| str_of(c, "baseUrl") != base) {
                return Err("Nouvelle adresse : saisissez de nouveau la clé API.".into());
            }
            if let Some(key) = new_key {
                if key.len() > 400 || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
                    return Err("Clé invalide : collez-la sans espace ni retour à la ligne.".into());
                }
                secret_entry(&id)?.set_password(key).map_err(|_| "Impossible d’enregistrer la clé dans le Trousseau.")?;
                has_key = true;
            }
            if kind == "anthropic" && !has_key {
                return Err("Une clé API Anthropic est nécessaire.".into());
            }
            let conn = json!({
                "id": id, "kind": kind, "label": label, "baseUrl": base, "model": model,
                "hasKey": has_key, "local": is_local(&base),
                "lastTest": existing.as_ref().map_or(Value::Null, |c| c["lastTest"].clone()),
            });
            list.retain(|c| str_of(c, "id") != id);
            list.push(conn.clone());
            store(root, &list)?;
            Ok(conn)
        }
        "remove" => {
            let mut list = load(root)?;
            let conn = find(&list, &args)?;
            match secret_entry(str_of(&conn, "id"))?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(_) => return Err("Impossible de supprimer la clé du Trousseau.".into()),
            }
            list.retain(|c| c["id"] != conn["id"]);
            store(root, &list)?;
            Ok(json!(true))
        }
        "models" => {
            let conn = find(&load(root)?, &args)?;
            Ok(json!(models(&conn, secret(&conn)?.as_deref())?))
        }
        "test" => {
            let mut list = load(root)?;
            let conn = find(&list, &args)?;
            let started = Instant::now();
            let outcome = secret(&conn)
                .and_then(|key| ask_prompt(&conn, key.as_deref(), TEST_PROMPT))
                .and_then(|r| if r.0.is_empty() { Err("Le service a répondu sans texte.".to_owned()) } else { Ok(r) });
            let ms = started.elapsed().as_millis() as u64;
            let at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
            let last = json!({ "ok": outcome.is_ok(), "at": at, "ms": ms, "model": conn["model"] });
            for c in list.iter_mut().filter(|c| c["id"] == conn["id"]) {
                c["lastTest"] = last.clone();
            }
            store(root, &list)?;
            outcome.map(|(reply, model)| json!({ "reported":model, "reply": reply.chars().take(200).collect::<String>(), "ms": ms }))
        }
        _ => Err("Opération de connexion inconnue.".into()),
    }
}

#[cfg(all(test, unix))]
#[path = "connect_tests.rs"]
mod tests;

/// Snapshot des seuls destinataires autorisés. Aucune clé dans l’aperçu.
pub fn recipients(root: &Path, private: bool, task: &str, exclude: Option<&str>) -> Result<Vec<Value>> {
    let list = load(root)?;
    let mut result = vec![];
    let settings = routing(root);
    let ids = if let Some(first) = exclude {
        let id = str_of(&settings, "verifier");
        if id.is_empty() || id == first || !agent_exists(root, id)? || (private && !is_local_agent(root, id)?) {
            return Ok(result);
        }
        vec![id.to_owned()]
    } else {
        route(root, private)?
    };
    for id in ids {
        if let Some(name) = id.strip_prefix("cli:") {
            if !private {
                let mut target = model_choice::resolved(&settings, name, task)?;
                target["id"] = json!(id);
                target["label"] = json!(if name == "claude" { "Claude Code" } else { "Codex" });
                target["local"] = json!(false);
                result.push(target);
            }
        } else {
            let c = find(&list, &json!({"id":id}))?;
            let base = endpoint(str_of(&c, "baseUrl"))?;
            let local = is_local(&base);
            if (!private || local) && !str_of(&c, "model").is_empty() {
                result.push(json!({"id":id,"label":c["label"],"kind":c["kind"],"baseUrl":base,
                    "model":c["model"],"local":local,"hasKey":c["hasKey"]}));
            }
        }
    }
    Ok(result)
}

pub fn generate(target: &Value, prompt: &str) -> Result<Answer> {
    if let Some(name) = str_of(target, "id").strip_prefix("cli:") {
        return cli_prompt(cli(name)?, &providers::search_paths(), prompt, target);
    }
    ask_prompt(target, secret(target)?.as_deref(), prompt)
}
