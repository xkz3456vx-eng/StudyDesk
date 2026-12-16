// Profil étudiant (directive V7.2) : mémoire personnelle de référence, partagée
// par l'élève, Claude Code et Codex. Toutes les règles d'accès sont ici, pour que
// l'application et le serveur MCP appliquent exactement les mêmes.
use crate::store::Store;
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{OptionalExtension, Row, Transaction, TransactionBehavior, params};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

type Result<T> = std::result::Result<T, String>;

pub const SECTIONS: [(&str, &str); 12] = [
    ("identity", "Identité et parcours"),
    ("studies", "Études et matières"),
    ("goals", "Objectifs"),
    ("orientation", "Orientation et projets"),
    ("methods", "Méthodes de travail"),
    ("preferences", "Préférences pédagogiques"),
    ("knowledge", "Connaissances maîtrisées"),
    ("difficulties", "Difficultés"),
    ("interests", "Centres d’intérêt et motivations"),
    ("schedule", "Disponibilités et échéances"),
    ("recommendations", "Recommandations pédagogiques"),
    ("instructions", "Instructions pour les agents"),
];
/// Operations that never write. Everything else is a write and rewrites STUDENT_PROFILE.md.
pub const READS: [&str; 8] = [
    "list", "search", "context", "history", "evidence", "settings", "export", "markdown",
];
const CORE: [&str; 5] = ["identity", "studies", "goals", "preferences", "instructions"];
const COLUMNS: &str = "id, section, label, text, origin, status, confidence, source, evidence, author, locked, version, createdAt, updatedAt";
const LOCKED: &str = "Information verrouillée par l’élève : les agents ne peuvent pas la modifier.";
const OWNED: &str = "Information saisie par l’élève : proposez une nouvelle entrée ou demandez-lui de la modifier dans StudyDesk.";

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Lowercase, without French accents or punctuation: used for search,
/// duplicate detection and the fingerprints of forgotten information.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => out.push('a'),
            'ç' => out.push('c'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' => out.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
            'ÿ' => out.push('y'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            c if c.is_alphanumeric() => out.push(c),
            _ if !out.is_empty() && !out.ends_with(' ') => out.push(' '),
            _ => {}
        }
    }
    out.trim_end().to_owned()
}

fn fingerprint(section: &str, text: &str) -> String {
    format!("{:x}", Sha256::digest(format!("{section}\n{}", fold(text))))
}

fn section_label(key: &str) -> Option<&'static str> {
    SECTIONS.iter().find(|(k, _)| *k == key).map(|(_, l)| *l)
}

fn text(args: &Value, key: &str, max: usize, required: bool) -> Result<Option<String>> {
    match &args[key] {
        Value::Null if !required => Ok(None),
        Value::String(s) => {
            let s = s.trim();
            if (required && s.is_empty()) || s.contains('\0') || s.chars().count() > max {
                return Err(format!("Champ « {key} » vide ou trop long ({max} caractères au plus)."));
            }
            Ok(Some(s.to_owned()))
        }
        _ => Err(format!("Champ « {key} » manquant ou invalide.")),
    }
}

fn evidence(args: &Value) -> Result<String> {
    let list = match &args["evidence"] {
        Value::Null => vec![],
        Value::Array(items) if items.len() <= 20 => items
            .iter()
            .map(|v| match v.as_str().map(str::trim) {
                Some(s) if !s.is_empty() && s.chars().count() <= 500 && !s.contains('\0') => Ok(json!(s)),
                _ => Err("Chaque preuve doit être un texte de 1 à 500 caractères."),
            })
            .collect::<std::result::Result<Vec<_>, _>>()?,
        _ => return Err("Les preuves forment une liste de 20 textes au plus.".into()),
    };
    Ok(Value::Array(list).to_string())
}

fn confidence(args: &Value) -> Result<Option<f64>> {
    match &args["confidence"] {
        Value::Null => Ok(None),
        v => v
            .as_f64()
            .filter(|c| (0.0..=1.0).contains(c))
            .map(Some)
            .ok_or_else(|| "La confiance est un nombre entre 0 et 1.".into()),
    }
}

fn entry(r: &Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "section": r.get::<_, String>(1)?,
        "label": r.get::<_, String>(2)?, "text": r.get::<_, String>(3)?,
        "origin": r.get::<_, String>(4)?, "status": r.get::<_, String>(5)?,
        "confidence": r.get::<_, Option<f64>>(6)?, "source": r.get::<_, String>(7)?,
        "evidence": serde_json::from_str::<Value>(&r.get::<_, String>(8)?).unwrap_or(json!([])),
        "author": r.get::<_, String>(9)?, "locked": r.get::<_, bool>(10)?,
        "version": r.get::<_, i64>(11)?, "createdAt": r.get::<_, String>(12)?,
        "updatedAt": r.get::<_, String>(13)?,
    }))
}

fn history_row(r: &Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "version": r.get::<_, i64>(1)?,
        "action": r.get::<_, String>(2)?, "actor": r.get::<_, String>(3)?,
        "at": r.get::<_, String>(4)?, "section": r.get::<_, String>(5)?,
        "label": r.get::<_, String>(6)?, "text": r.get::<_, String>(7)?,
        "origin": r.get::<_, String>(8)?, "status": r.get::<_, String>(9)?,
        "confidence": r.get::<_, Option<f64>>(10)?, "source": r.get::<_, String>(11)?,
        "evidence": serde_json::from_str::<Value>(&r.get::<_, String>(12)?).unwrap_or(json!([])),
        "locked": r.get::<_, bool>(13)?,
    }))
}

fn str_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

fn order(section: &str) -> usize {
    SECTIONS.iter().position(|(k, _)| *k == section).unwrap_or(SECTIONS.len())
}

impl Store {
    pub fn profile(&self, op: &str, args: Value, author: &str) -> Result<Value> {
        if !matches!(author, "user" | "claude" | "codex") {
            return Err("Auteur inconnu.".into());
        }
        if READS.contains(&op) {
            return self.profile_read(op, &args, author);
        }
        // Take the write lock before reading versions, as for documents.
        let tx = Transaction::new_unchecked(&self.0, TransactionBehavior::Immediate).map_err(err)?;
        let out = self.profile_write(op, &args, author)?;
        tx.commit().map_err(err)?;
        if matches!(op, "forget" | "reset") {
            // Move the deletion out of the WAL now, so the text leaves both files.
            self.0.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").map_err(err)?;
        }
        Ok(out)
    }

    fn setting(&self, key: &str) -> Result<Option<Value>> {
        self.0
            .query_row("SELECT value FROM profile_settings WHERE key=?", [key], |r| r.get::<_, String>(0))
            .optional()
            .map_err(err)?
            .map(|s| serde_json::from_str(&s).map_err(err))
            .transpose()
    }

    fn settings(&self) -> Result<Value> {
        let learning = self.setting("learning")?.and_then(|v| v.as_bool()).unwrap_or(true);
        let shared = self
            .setting("shared")?
            .unwrap_or_else(|| json!(SECTIONS.iter().map(|(k, _)| *k).collect::<Vec<_>>()));
        Ok(json!({
            "learning": learning, "shared": shared,
            "sections": SECTIONS.iter().map(|(k, l)| json!({"key": k, "label": l})).collect::<Vec<_>>(),
        }))
    }

    /// The student decides which sections the agents may read or change.
    fn visible(&self, author: &str, section: &str) -> Result<bool> {
        Ok(author == "user"
            || self.settings()?["shared"]
                .as_array()
                .is_some_and(|s| s.iter().any(|k| k == section)))
    }

    pub fn tutor_entry(&self, args: &Value) -> Result<Value> {
        let e = self.current(args, "assistant")?;
        if e["locked"] == true || e["status"] != "active" || e["origin"] != "declared" {
            return Err("Choisissez une déclaration active et non verrouillée.".into());
        }
        Ok(e)
    }

    pub fn tutor_context(&self, goals_only: bool) -> Result<Vec<Value>> {
        let sections: &[&str] = if goals_only { &["goals"] } else {
            &["goals", "studies", "methods", "preferences", "instructions"]
        };
        let mut out = Vec::new();
        for entry in self.entries("assistant")? {
            if entry["status"] == "active" && sections.contains(&str_of(&entry, "section")) {
                out.push(json!({"section":section_label(str_of(&entry, "section")),
                    "texte":entry["text"], "origine":entry["origin"]}));
            }
        }
        out.sort_by_key(|e| e["origine"] != "declared");
        out.truncate(8);
        if out.is_empty() {
            return Err("Aucune information confirmée et partagée pour cette demande.".into());
        }
        Ok(out)
    }

    fn entries(&self, author: &str) -> Result<Vec<Value>> {
        let mut stmt = self.0.prepare(&format!("SELECT {COLUMNS} FROM profile_entries")).map_err(err)?;
        let rows = stmt.query_map([], entry).map_err(err)?;
        let mut list = Vec::new();
        for row in rows {
            let row = row.map_err(err)?;
            if self.visible(author, str_of(&row, "section"))? {
                list.push(row);
            }
        }
        list.sort_by(|a, b| {
            (order(str_of(a, "section")), str_of(a, "createdAt"))
                .cmp(&(order(str_of(b, "section")), str_of(b, "createdAt")))
        });
        Ok(list)
    }

    fn get(&self, args: &Value, author: &str) -> Result<Value> {
        let id = args["id"].as_str().filter(|s| Uuid::parse_str(s).is_ok()).ok_or("Identifiant invalide.")?;
        let row = self
            .0
            .query_row(&format!("SELECT {COLUMNS} FROM profile_entries WHERE id=?"), [id], entry)
            .optional()
            .map_err(err)?
            .ok_or("Information introuvable ou oubliée.")?;
        if !self.visible(author, str_of(&row, "section"))? {
            return Err("Section non partagée avec les agents.".into());
        }
        Ok(row)
    }

    fn current(&self, args: &Value, author: &str) -> Result<Value> {
        let row = self.get(args, author)?;
        if args["version"] != row["version"] {
            return Err("Conflit de version : relisez le profil avant de le modifier.".into());
        }
        Ok(row)
    }

    fn history_of(&self, id: &str) -> Result<Vec<Value>> {
        let mut stmt = self
            .0
            .prepare(
                "SELECT id, version, action, actor, at, section, label, text, origin, status, confidence,
                 source, evidence, locked FROM profile_history WHERE id=? ORDER BY version DESC, seq DESC",
            )
            .map_err(err)?;
        let rows = stmt.query_map([id], history_row).map_err(err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(err)
    }

    fn profile_read(&self, op: &str, args: &Value, author: &str) -> Result<Value> {
        let archived = args["includeArchived"].as_bool().unwrap_or(false);
        let live = |e: &Value| archived || e["status"] != "archived";
        match op {
            "list" => {
                let only: Vec<&str> = args["sections"]
                    .as_array()
                    .map(|a| a.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                let list: Vec<Value> = self
                    .entries(author)?
                    .into_iter()
                    .filter(|e| live(e) && (only.is_empty() || only.contains(&str_of(e, "section"))))
                    .collect();
                Ok(json!({ "entries": list }))
            }
            "search" => {
                let query = fold(&text(args, "query", 256, true)?.unwrap_or_default());
                let list: Vec<Value> = self
                    .entries(author)?
                    .into_iter()
                    .filter(|e| live(e) && fold(&format!("{} {}", str_of(e, "label"), str_of(e, "text"))).contains(&query))
                    .collect();
                Ok(json!({ "entries": list }))
            }
            "context" => {
                // Deterministic selection: core sections first, then entries sharing
                // words with the task. Never the whole profile by default.
                let task = text(args, "task", 2000, false)?.unwrap_or_default();
                let words: Vec<String> = fold(&task).split(' ').filter(|w| w.chars().count() >= 4).map(str::to_owned).collect();
                let limit = args["limit"].as_u64().unwrap_or(30).clamp(1, 100) as usize;
                let mut scored: Vec<(usize, Value)> = self
                    .entries(author)?
                    .into_iter()
                    .filter(|e| e["status"] != "archived")
                    .map(|e| {
                        let body = fold(&format!("{} {}", str_of(&e, "label"), str_of(&e, "text")));
                        let hits = words.iter().filter(|w| body.contains(w.as_str())).count();
                        (hits * 3 + 2 * usize::from(CORE.contains(&str_of(&e, "section"))), e)
                    })
                    .collect();
                scored.sort_by(|a, b| b.0.cmp(&a.0));
                let omitted = scored.len().saturating_sub(limit);
                let entries: Vec<Value> = scored.into_iter().take(limit).map(|(_, e)| e).collect();
                Ok(json!({
                    "entries": entries, "omitted": omitted,
                    "notice": "Les observations « proposed » sont des hypothèses non confirmées par l’élève. Les informations « declared » priment sur les observations.",
                }))
            }
            "history" => {
                let row = self.get(args, author)?;
                Ok(json!({ "history": self.history_of(str_of(&row, "id"))? }))
            }
            "evidence" => {
                let row = self.get(args, author)?;
                let history = self.history_of(str_of(&row, "id"))?;
                let mut actors: Vec<&str> = history.iter().map(|h| str_of(h, "actor")).collect();
                actors.sort();
                actors.dedup();
                Ok(json!({
                    "id": row["id"], "origin": row["origin"], "status": row["status"],
                    "confidence": row["confidence"], "source": row["source"], "evidence": row["evidence"],
                    "author": row["author"], "createdAt": row["createdAt"], "updatedAt": row["updatedAt"],
                    "actors": actors, "changes": history.len(),
                }))
            }
            "settings" => self.settings(),
            "export" => {
                let entries = self.entries(author)?;
                let mut history = Vec::new();
                for e in &entries {
                    history.extend(self.history_of(str_of(e, "id"))?);
                }
                let mut out = json!({
                    "format": 1, "exportedAt": now(), "settings": self.settings()?,
                    "entries": entries, "history": history,
                    "markdown": self.profile_markdown()?,
                });
                if author == "user" {
                    let mut stmt = self.0.prepare("SELECT hash FROM profile_forgotten").map_err(err)?;
                    let hashes = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(err)?;
                    out["forgotten"] = json!(hashes.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?);
                } else {
                    out["markdown"] = Value::Null;
                }
                Ok(out)
            }
            "markdown" => Ok(json!({ "markdown": self.profile_markdown()? })),
            _ => Err("Opération de profil inconnue.".into()),
        }
    }

    fn log(&self, e: &Value, action: &str, actor: &str) -> Result<()> {
        self.0
            .execute(
                "INSERT INTO profile_history(id, version, action, actor, at, section, label, text, origin,
                 status, confidence, source, evidence, locked) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                params![
                    str_of(e, "id"), e["version"].as_i64(), action, actor, str_of(e, "updatedAt"),
                    str_of(e, "section"), str_of(e, "label"), str_of(e, "text"), str_of(e, "origin"),
                    str_of(e, "status"), e["confidence"].as_f64(), str_of(e, "source"),
                    e["evidence"].to_string(), e["locked"].as_bool(),
                ],
            )
            .map_err(err)?;
        Ok(())
    }

    /// Writes the new state of an entry with the next version, then logs it.
    fn put(&self, mut e: Value, action: &str, actor: &str) -> Result<Value> {
        e["version"] = json!(e["version"].as_i64().unwrap_or(0) + 1);
        e["updatedAt"] = json!(now());
        e["author"] = json!(actor);
        self.0
            .execute(
                "UPDATE profile_entries SET section=?, label=?, text=?, origin=?, status=?, confidence=?,
                 source=?, evidence=?, author=?, locked=?, version=?, updatedAt=? WHERE id=?",
                params![
                    str_of(&e, "section"), str_of(&e, "label"), str_of(&e, "text"), str_of(&e, "origin"),
                    str_of(&e, "status"), e["confidence"].as_f64(), str_of(&e, "source"),
                    e["evidence"].to_string(), actor, e["locked"].as_bool(), e["version"].as_i64(),
                    str_of(&e, "updatedAt"), str_of(&e, "id"),
                ],
            )
            .map_err(err)?;
        self.log(&e, action, actor)?;
        Ok(e)
    }

    fn forgotten(&self, section: &str, text: &str) -> Result<bool> {
        self.0
            .query_row("SELECT 1 FROM profile_forgotten WHERE hash=?", [fingerprint(section, text)], |_| Ok(()))
            .optional()
            .map(|r| r.is_some())
            .map_err(err)
    }

    fn duplicate(&self, section: &str, text: &str, except: &str) -> Result<Option<String>> {
        let key = fold(text);
        Ok(self
            .entries("user")?
            .into_iter()
            .find(|e| e["status"] != "archived" && str_of(e, "section") == section && str_of(e, "id") != except && fold(str_of(e, "text")) == key)
            .map(|e| str_of(&e, "id").to_owned()))
    }

    fn check_text(&self, section: &str, body: &str, author: &str, except: &str) -> Result<()> {
        if author != "user" && self.forgotten(section, body)? {
            return Err("Information supprimée par l’élève : elle ne doit pas être réintroduite.".into());
        }
        if let Some(id) = self.duplicate(section, body, except)? {
            return Err(format!("Cette information figure déjà dans le profil ({id})."));
        }
        Ok(())
    }

    fn profile_write(&self, op: &str, args: &Value, author: &str) -> Result<Value> {
        let agent = author != "user";
        let user_only = || if agent { Err("Opération réservée à l’élève dans StudyDesk.".to_owned()) } else { Ok(()) };
        // Agents never change locked entries, nor entries the student wrote last.
        let agent_may = |e: &Value, owned_too: bool| -> Result<()> {
            if agent && e["locked"] == true {
                return Err(LOCKED.into());
            }
            if agent && !owned_too && e["author"] == "user" {
                return Err(OWNED.into());
            }
            Ok(())
        };
        match op {
            "acceptSuggestion" => {
                user_only()?;
                if args["confirm"] != true {
                    return Err("Confirmez cette proposition avant de la conserver.".into());
                }
                // Une révision conserve la version active jusqu'au clic de l'élève.
                if args["id"].is_string() {
                    let mut e = self.tutor_entry(args)?;
                    let body = text(args, "text", 4000, true)?.unwrap_or_default();
                    self.check_text(str_of(&e, "section"), &body, "assistant", str_of(&e, "id"))?;
                    e["text"] = json!(body);
                    e["source"] = json!(text(args, "source", 200, true)?);
                    return self.put(e, "confirm", "user");
                }
                if args["origin"] == "observed" {
                    let reference = &args["document"];
                    let item = self.call("read", reference.clone())?;
                    if item["deleted"] != false || item["version"] != reference["version"]
                        || !matches!(item["kind"].as_str(), Some("exercise" | "exam")) {
                        return Err("Le travail a changé. Demandez une nouvelle observation.".into());
                    }
                }
                let pending = self.profile_write("add", args, "assistant")?;
                self.profile_write("confirm", &pending, "user")
            }
            "add" => {
                // Schéma v2 : l’élève dépose la proposition du fournisseur.
                // L’historique distingue le modèle de la confirmation de l’élève.
                let owner = if author == "assistant" { "user" } else { author };
                let section = text(args, "section", 40, true)?.unwrap_or_default();
                section_label(&section).ok_or("Section inconnue.")?;
                if !self.visible(author, &section)? {
                    return Err("Section non partagée avec les agents.".into());
                }
                let body = text(args, "text", 4000, true)?.unwrap_or_default();
                let origin = args["origin"].as_str().unwrap_or("declared");
                let allowed = if agent { ["declared", "observed"] } else { ["declared", "verified"] };
                if !allowed.contains(&origin) {
                    return Err("Catégorie d’information non autorisée pour cet auteur.".into());
                }
                let observed = origin == "observed";
                if observed && !self.settings()?["learning"].as_bool().unwrap_or(true) {
                    return Err("Apprentissage automatique désactivé par l’élève.".into());
                }
                let confidence = confidence(args)?;
                if observed && confidence.is_none() {
                    return Err("Une observation exige un niveau de confiance entre 0 et 1.".into());
                }
                let source = text(args, "source", 200, observed)?.unwrap_or_default();
                self.check_text(&section, &body, author, "")?;
                if !agent {
                    // An explicit entry by the student lifts an earlier « oublie ».
                    self.0.execute("DELETE FROM profile_forgotten WHERE hash=?", [fingerprint(&section, &body)]).map_err(err)?;
                }
                let at = now();
                let e = json!({
                    "id": Uuid::new_v4().to_string(), "section": section,
                    "label": text(args, "label", 200, false)?.unwrap_or_default(), "text": body,
                    // Anything an agent writes waits for the student's confirmation,
                    // while staying visible at once to both agents as unconfirmed.
                    "origin": origin, "status": if agent { "proposed" } else { "active" },
                    "confidence": if observed { confidence } else { None },
                    "source": source, "evidence": serde_json::from_str::<Value>(&evidence(args)?).map_err(err)?,
                    "author": owner, "locked": false, "version": 1, "createdAt": at, "updatedAt": at,
                });
                self.0
                    .execute(
                        &format!("INSERT INTO profile_entries({COLUMNS}) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)"),
                        params![
                            str_of(&e, "id"), str_of(&e, "section"), str_of(&e, "label"), str_of(&e, "text"),
                            str_of(&e, "origin"), str_of(&e, "status"), e["confidence"].as_f64(),
                            str_of(&e, "source"), e["evidence"].to_string(), owner, false, 1, at, at,
                        ],
                    )
                    .map_err(err)?;
                self.log(&e, "create", author)?;
                Ok(e)
            }
            "update" => {
                let mut e = self.current(args, author)?;
                agent_may(&e, false)?;
                if let Some(section) = text(args, "section", 40, false)? {
                    section_label(&section).ok_or("Section inconnue.")?;
                    if !self.visible(author, &section)? {
                        return Err("Section non partagée avec les agents.".into());
                    }
                    e["section"] = json!(section);
                }
                if let Some(label) = text(args, "label", 200, false)? {
                    e["label"] = json!(label);
                }
                if let Some(body) = text(args, "text", 4000, false)? {
                    e["text"] = json!(body);
                }
                if args.get("confidence").is_some() && e["origin"] == "observed" {
                    e["confidence"] = json!(confidence(args)?);
                }
                if args.get("evidence").is_some() {
                    e["evidence"] = serde_json::from_str(&evidence(args)?).map_err(err)?;
                }
                if let Some(status) = args["status"].as_str() {
                    let allowed: &[&str] = if agent { &["archived"] } else { &["active", "proposed", "archived"] };
                    if !allowed.contains(&status) {
                        return Err("Statut non autorisé.".into());
                    }
                    e["status"] = json!(status);
                }
                let (section, body, id) = (str_of(&e, "section").to_owned(), str_of(&e, "text").to_owned(), str_of(&e, "id").to_owned());
                self.check_text(&section, &body, author, &id)?;
                self.put(e, "update", author)
            }
            "correct" => {
                // A correction relayed from the student outranks the earlier deduction.
                let mut e = self.current(args, author)?;
                agent_may(&e, false)?;
                let body = text(args, "text", 4000, true)?.unwrap_or_default();
                let (section, id) = (str_of(&e, "section").to_owned(), str_of(&e, "id").to_owned());
                self.check_text(&section, &body, author, &id)?;
                e["text"] = json!(body);
                if let Some(label) = text(args, "label", 200, false)? {
                    e["label"] = json!(label);
                }
                e["origin"] = json!("declared");
                e["status"] = json!(if agent { "proposed" } else { "active" });
                e["confidence"] = Value::Null;
                self.put(e, "correct", author)
            }
            "confirm" => {
                user_only()?;
                let mut e = self.current(args, author)?;
                if e["status"] != "proposed" {
                    return Err("Seule une observation proposée peut être confirmée.".into());
                }
                e["status"] = json!("active");
                self.put(e, "confirm", author)
            }
            "lock" => {
                let mut e = self.current(args, author)?;
                let locked = args["locked"].as_bool().unwrap_or(true);
                if agent && !locked {
                    return Err("Seul l’élève peut déverrouiller une information.".into());
                }
                e["locked"] = json!(locked);
                self.put(e, if locked { "lock" } else { "unlock" }, author)
            }
            "forget" => {
                // Removes the entry and every past version, keeps a content-free fingerprint.
                let e = self.current(args, author)?;
                agent_may(&e, true)?;
                if let Some(origin) = args["expectOrigin"].as_str()
                    && e["origin"] != origin
                {
                    return Err(format!("Cette information n’est pas de catégorie « {origin} »."));
                }
                let id = str_of(&e, "id");
                // Every wording the entry ever had is blocked, not only the last one.
                let mut versions = self.history_of(id)?;
                versions.push(e.clone());
                for v in &versions {
                    self.0
                        .execute(
                            "INSERT OR IGNORE INTO profile_forgotten(hash, at) VALUES(?, ?)",
                            params![fingerprint(str_of(v, "section"), str_of(v, "text")), now()],
                        )
                        .map_err(err)?;
                }
                self.0.execute("DELETE FROM profile_history WHERE id=?", [id]).map_err(err)?;
                self.0.execute("DELETE FROM profile_entries WHERE id=?", [id]).map_err(err)?;
                Ok(json!({ "forgotten": id }))
            }
            "restore" => {
                user_only()?;
                let e = self.current(args, author)?;
                let wanted = args["restoreVersion"].as_i64().ok_or("Version à restaurer invalide.")?;
                let old = self
                    .history_of(str_of(&e, "id"))?
                    .into_iter()
                    .find(|h| h["version"] == wanted)
                    .ok_or("Version introuvable.")?;
                let mut next = e.clone();
                for key in ["section", "label", "text", "origin", "status", "confidence", "source", "evidence", "locked"] {
                    next[key] = old[key].clone();
                }
                let (section, body, id) = (str_of(&next, "section").to_owned(), str_of(&next, "text").to_owned(), str_of(&next, "id").to_owned());
                self.check_text(&section, &body, author, &id)?;
                self.put(next, "restore", author)
            }
            "consolidate" => {
                // Deterministic only: exact duplicates are archived, same-label
                // conflicts are reported for the student to settle.
                let live: Vec<Value> = self.entries(author)?.into_iter().filter(|e| e["status"] != "archived").collect();
                let rank = |e: &Value| {
                    (
                        e["locked"] == true,
                        match str_of(e, "origin") { "declared" => 2, "verified" => 1, _ => 0 },
                        e["status"] == "active",
                        str_of(e, "updatedAt").to_owned(),
                    )
                };
                let mut archived = Vec::new();
                let mut conflicts = Vec::new();
                for (i, a) in live.iter().enumerate() {
                    for b in &live[i + 1..] {
                        if a["section"] != b["section"] {
                            continue;
                        }
                        if fold(str_of(a, "text")) == fold(str_of(b, "text")) {
                            let drop = if rank(a) >= rank(b) { b } else { a };
                            if archived.contains(&drop["id"]) || drop["locked"] == true || (agent && drop["author"] == "user") {
                                continue;
                            }
                            let mut d = drop.clone();
                            d["status"] = json!("archived");
                            archived.push(drop["id"].clone());
                            self.put(d, "consolidate", author)?;
                        } else if !str_of(a, "label").is_empty() && fold(str_of(a, "label")) == fold(str_of(b, "label")) {
                            conflicts.push(json!({"section": a["section"], "label": a["label"], "ids": [a["id"], b["id"]]}));
                        }
                    }
                }
                Ok(json!({ "archived": archived, "contradictions": conflicts }))
            }
            "configure" => {
                user_only()?;
                if let Some(learning) = args.get("learning") {
                    let learning = learning.as_bool().ok_or("Valeur invalide.")?;
                    self.0
                        .execute("INSERT OR REPLACE INTO profile_settings(key, value) VALUES('learning', ?)", [json!(learning).to_string()])
                        .map_err(err)?;
                }
                if let Some(shared) = args.get("shared") {
                    let list = shared.as_array().ok_or("Liste de sections invalide.")?;
                    if !list.iter().all(|s| s.as_str().and_then(section_label).is_some()) {
                        return Err("Section inconnue.".into());
                    }
                    self.0
                        .execute("INSERT OR REPLACE INTO profile_settings(key, value) VALUES('shared', ?)", [shared.to_string()])
                        .map_err(err)?;
                }
                self.settings()
            }
            "reset" => {
                user_only()?;
                self.0.execute_batch("DELETE FROM profile_history; DELETE FROM profile_entries;").map_err(err)?;
                Ok(json!({ "reset": true }))
            }
            "import" => {
                user_only()?;
                let data = &args["data"];
                if data["format"] != 1 {
                    return Err("Format de profil inconnu.".into());
                }
                let (mut imported, mut skipped) = (0, 0);
                for e in data["entries"].as_array().ok_or("Profil invalide.")? {
                    let id = str_of(e, "id");
                    let valid = Uuid::parse_str(id).is_ok()
                        && section_label(str_of(e, "section")).is_some()
                        && !str_of(e, "text").trim().is_empty()
                        && str_of(e, "text").chars().count() <= 4000
                        && str_of(e, "label").chars().count() <= 200
                        && DateTime::parse_from_rfc3339(str_of(e, "createdAt")).is_ok()
                        && DateTime::parse_from_rfc3339(str_of(e, "updatedAt")).is_ok();
                    // CHECK constraints reject unknown origins, statuses and authors.
                    let inserted = valid
                        && self
                            .0
                            .execute(
                                &format!("INSERT OR IGNORE INTO profile_entries({COLUMNS}) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)"),
                                params![
                                    id, str_of(e, "section"), str_of(e, "label"), str_of(e, "text"),
                                    str_of(e, "origin"), str_of(e, "status"), e["confidence"].as_f64(),
                                    str_of(e, "source"), e["evidence"].to_string(), str_of(e, "author"),
                                    e["locked"].as_bool().unwrap_or(false), e["version"].as_i64().unwrap_or(1),
                                    str_of(e, "createdAt"), str_of(e, "updatedAt"),
                                ],
                            )
                            .map_err(|_| "Entrée de profil invalide dans le fichier importé.")?
                            == 1;
                    if !inserted {
                        skipped += 1;
                        continue;
                    }
                    imported += 1;
                    for h in data["history"].as_array().into_iter().flatten().filter(|h| h["id"] == id) {
                        self.log(&json!({
                            "id": id, "version": h["version"], "updatedAt": h["at"], "section": h["section"],
                            "label": h["label"], "text": h["text"], "origin": h["origin"], "status": h["status"],
                            "confidence": h["confidence"], "source": h["source"], "evidence": h["evidence"],
                            "locked": h["locked"],
                        }), str_of(h, "action"), str_of(h, "actor"))?;
                    }
                }
                for hash in data["forgotten"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                        self.0.execute("INSERT OR IGNORE INTO profile_forgotten(hash, at) VALUES(?, ?)", params![hash, now()]).map_err(err)?;
                    }
                }
                if let Some(settings) = data.get("settings") {
                    let mut patch = Map::new();
                    for key in ["learning", "shared"] {
                        if let Some(v) = settings.get(key) {
                            patch.insert(key.into(), v.clone());
                        }
                    }
                    self.profile_write("configure", &Value::Object(patch), author)?;
                }
                Ok(json!({ "imported": imported, "skipped": skipped }))
            }
            _ => Err("Opération de profil inconnue.".into()),
        }
    }

    /// Render of the database, the only source of truth. Deterministic: the same
    /// profile always gives the same file.
    pub fn profile_markdown(&self) -> Result<String> {
        let entries: Vec<Value> = self.entries("user")?.into_iter().filter(|e| e["status"] != "archived").collect();
        let date = |s: &str| s.get(..10).unwrap_or(s).to_owned();
        let latest = entries.iter().map(|e| str_of(e, "updatedAt")).max().map(date).unwrap_or_default();
        let mut md = String::from("# Profil étudiant\n\n");
        md += "Fichier produit par StudyDesk à partir de sa base locale, qui fait référence. Il est réécrit à chaque modification : modifier le profil dans « Mon profil étudiant » ou avec les outils MCP `student_profile_*`.\n\n";
        md += "Légende : **déclaré** = information donnée par l’élève ; **vérifié** = information scolaire vérifiée ; **observation proposée** = hypothèse de l’IA non confirmée ; **observation** = hypothèse confirmée par l’élève. Les informations verrouillées ne peuvent pas être modifiées par les agents.\n\n";
        if !latest.is_empty() {
            md += &format!("Dernière modification : {latest}.\n\n");
        }
        for (key, label) in SECTIONS {
            md += &format!("## {label}\n\n");
            let list: Vec<&Value> = entries.iter().filter(|e| str_of(e, "section") == key).collect();
            if list.is_empty() {
                md += "_Aucune information._\n\n";
                continue;
            }
            for e in list {
                let mut tags = vec![match (str_of(e, "origin"), str_of(e, "status")) {
                    ("declared", "proposed") => "déclaré via un agent, à confirmer".to_owned(),
                    ("declared", _) => "déclaré".to_owned(),
                    ("verified", _) => "vérifié".to_owned(),
                    (_, "proposed") => "observation proposée".to_owned(),
                    _ => "observation".to_owned(),
                }];
                if let Some(c) = e["confidence"].as_f64() {
                    tags.push(format!("confiance {} %", (c * 100.0).round()));
                }
                if !str_of(e, "source").is_empty() {
                    tags.push(format!("source : {}", str_of(e, "source")));
                }
                tags.push(match str_of(e, "author") { "user" => "élève".into(), a => a.to_owned() });
                tags.push(date(str_of(e, "updatedAt")));
                if e["locked"] == true {
                    tags.push("verrouillé".into());
                }
                let label = str_of(e, "label");
                let body = str_of(e, "text").replace('\n', " ");
                md += &format!(
                    "- {}{body} _({})_\n",
                    if label.is_empty() { String::new() } else { format!("**{label}** : ") },
                    tags.join(" · ")
                );
            }
            md += "\n";
        }
        Ok(md)
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
