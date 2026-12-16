use super::*;
use crate::store::Store;
use rusqlite::Connection;
use tempfile::TempDir;

fn open() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("library.sqlite")).unwrap();
    (dir, store)
}

fn add(s: &Store, author: &str, args: Value) -> Value {
    s.profile("add", args, author).unwrap()
}

#[test]
fn v1_library_is_migrated_and_old_backups_stay_readable() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("library.sqlite");
    let v1 = Connection::open(&path).unwrap();
    v1.execute_batch(include_str!("schema.sql")).unwrap();
    v1.execute(
        "INSERT INTO items(id,kind,title,color,icon,year,due,done,meta,version,createdAt,updatedAt,content)
         VALUES('6b2f4c1e-1111-4a5b-9c3d-000000000001','note','Ancienne note','','','','',0,'{}',1,'2026','2026','')",
        [],
    )
    .unwrap();
    drop(v1);
    // A v1 backup is still accepted read-only, without migration.
    Store::open_read_only(&path).unwrap().check().unwrap();
    let store = Store::open(&path).unwrap();
    store.check().unwrap();
    let version: i64 = store.0.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 2);
    assert_eq!(store.call("list", json!({})).unwrap().as_array().unwrap().len(), 1);
    add(&store, "user", json!({"section": "studies", "label": "Niveau", "text": "Terminale"}));
}

#[test]
fn agents_propose_observations_and_respect_the_student() {
    let (_d, s) = open();
    let goal = add(&s, "user", json!({"section": "goals", "text": "Préparer un BTS CIEL"}));
    assert_eq!(goal["status"], "active");
    let seen = add(&s, "claude", json!({
        "section": "difficulties", "origin": "observed", "text": "Hésite sur les tableaux de signes",
        "confidence": 0.6, "source": "exercice", "evidence": ["Exercice 24 : signe oublié"],
    }));
    assert_eq!(seen["status"], "proposed");
    // Codex reads what Claude proposed: one shared profile.
    let shared = s.profile("list", json!({}), "codex").unwrap();
    assert_eq!(shared["entries"].as_array().unwrap().len(), 2);
    // An observation needs a confidence level and a source.
    assert!(s.profile("add", json!({"section": "methods", "origin": "observed", "text": "x", "source": "y"}), "codex").is_err());
    // Agents cannot claim verified school data, nor overwrite what the student wrote.
    assert!(s.profile("add", json!({"section": "studies", "origin": "verified", "text": "Note 15"}), "codex").is_err());
    let err = s.profile("update", json!({"id": goal["id"], "version": 1, "text": "Autre"}), "codex").unwrap_err();
    assert!(err.contains("saisie par l’élève"), "{err}");
    // Only the student confirms an observation.
    assert!(s.profile("confirm", json!({"id": seen["id"], "version": 1}), "claude").is_err());
    let ok = s.profile("confirm", json!({"id": seen["id"], "version": 1}), "user").unwrap();
    assert_eq!(ok["status"], "active");
    // A stale version is a conflict.
    let stale = s.profile("update", json!({"id": seen["id"], "version": 1, "status": "archived"}), "user").unwrap_err();
    assert!(stale.contains("Conflit"), "{stale}");
    // A fact relayed by an agent is visible at once but waits for confirmation.
    let relayed = add(&s, "codex", json!({"section": "goals", "text": "Intégrer une école d’ingénieurs"}));
    assert_eq!((relayed["origin"].as_str(), relayed["status"].as_str()), (Some("declared"), Some("proposed")));
}

#[test]
fn locks_learning_switch_and_shared_sections() {
    let (_d, s) = open();
    let note = add(&s, "codex", json!({"section": "methods", "origin": "observed", "text": "Révise mieux avec des fiches", "confidence": 0.5, "source": "quiz"}));
    let locked = s.profile("lock", json!({"id": note["id"], "version": 1, "locked": true}), "user").unwrap();
    let err = s.profile("correct", json!({"id": note["id"], "version": locked["version"], "text": "x"}), "claude").unwrap_err();
    assert!(err.contains("verrouillée"), "{err}");
    assert!(s.profile("forget", json!({"id": note["id"], "version": locked["version"]}), "claude").is_err());
    assert!(s.profile("lock", json!({"id": note["id"], "version": locked["version"], "locked": false}), "codex").is_err());

    s.profile("configure", json!({"learning": false, "shared": ["goals"]}), "user").unwrap();
    assert!(s.profile("configure", json!({"learning": true}), "claude").is_err());
    let err = s.profile("add", json!({"section": "goals", "origin": "observed", "text": "y", "confidence": 0.2, "source": "z"}), "claude").unwrap_err();
    assert!(err.contains("désactivé"), "{err}");
    // A section not shared is invisible and untouchable for agents.
    assert_eq!(s.profile("list", json!({}), "claude").unwrap()["entries"], json!([]));
    assert!(s.profile("history", json!({"id": note["id"]}), "claude").is_err());
    assert_eq!(s.profile("list", json!({}), "user").unwrap()["entries"].as_array().unwrap().len(), 1);
}

#[test]
fn forgetting_erases_text_and_blocks_reintroduction() {
    let (dir, s) = open();
    let secret = "Panique pendant les contrôles de physique";
    let e = add(&s, "claude", json!({"section": "difficulties", "origin": "observed", "text": secret, "confidence": 0.7, "source": "conversation"}));
    let e = s.profile("update", json!({"id": e["id"], "version": 1, "confidence": 0.8, "text": "Panique en contrôle de physique"}), "claude").unwrap();
    assert_eq!(s.profile("history", json!({"id": e["id"]}), "user").unwrap()["history"].as_array().unwrap().len(), 2);
    s.profile("forget", json!({"id": e["id"], "version": e["version"]}), "user").unwrap();
    assert!(s.profile("history", json!({"id": e["id"]}), "user").is_err());
    assert!(!s.profile_markdown().unwrap().contains("Panique"));
    // Same idea, other spelling: still refused for agents.
    let again = json!({"section": "difficulties", "origin": "observed", "text": "panique pendant les controles de physique !", "confidence": 0.9, "source": "quiz"});
    assert!(s.profile("add", again.clone(), "codex").unwrap_err().contains("ne doit pas être réintroduite"));
    // Every earlier wording is blocked too.
    let old = json!({"section": "difficulties", "origin": "observed", "text": secret, "confidence": 0.9, "source": "quiz"});
    assert!(s.profile("add", old, "claude").is_err());
    // The text is gone from the database file and its WAL, without any manual checkpoint.
    for file in ["library.sqlite", "library.sqlite-wal"] {
        let bytes = std::fs::read(dir.path().join(file)).unwrap_or_default();
        assert!(!bytes.windows(7).any(|w| w == b"Panique"), "{file}");
    }
    // The student may choose to enter it again explicitly.
    let mut mine = again;
    mine["origin"] = json!("declared");
    add(&s, "user", mine);
}

#[test]
fn history_restore_correction_and_consolidation() {
    let (_d, s) = open();
    let e = add(&s, "claude", json!({"section": "preferences", "origin": "observed", "text": "Préfère les schémas", "confidence": 0.4, "source": "conversation"}));
    let e = s.profile("correct", json!({"id": e["id"], "version": 1, "text": "Préfère les graphiques", "label": "Supports"}), "codex").unwrap();
    assert_eq!((e["origin"].as_str(), e["confidence"].is_null(), e["author"].as_str()), (Some("declared"), true, Some("codex")));
    // Relayed by an agent, the correction still awaits the student's confirmation.
    assert_eq!((e["status"].as_str(), e["label"].as_str()), (Some("proposed"), Some("Supports")));
    let back = s.profile("restore", json!({"id": e["id"], "version": 2, "restoreVersion": 1}), "user").unwrap();
    assert_eq!(back["text"], "Préfère les schémas");
    assert_eq!(back["version"], 3);
    let history = s.profile("history", json!({"id": e["id"]}), "user").unwrap()["history"].clone();
    let actors: Vec<&str> = history.as_array().unwrap().iter().map(|h| h["actor"].as_str().unwrap()).collect();
    assert_eq!(actors, ["user", "codex", "claude"]);
    let proof = s.profile("evidence", json!({"id": e["id"]}), "claude").unwrap();
    assert_eq!(proof["source"], "conversation");
    // Exact duplicates are refused at entry; same-label conflicts are reported.
    assert!(s.profile("add", json!({"section": "preferences", "text": "préfère les SCHÉMAS"}), "user").is_err());
    add(&s, "user", json!({"section": "orientation", "label": "Métier", "text": "Technicien réseau"}));
    add(&s, "user", json!({"section": "orientation", "label": "Métier", "text": "Développeur"}));
    let report = s.profile("consolidate", json!({}), "claude").unwrap();
    assert_eq!(report["contradictions"].as_array().unwrap().len(), 1);
    // The context starts with the core sections and the words of the task.
    let ctx = s.profile("context", json!({"task": "exercice sur les réseaux de technicien", "limit": 1}), "claude").unwrap();
    assert_eq!(ctx["entries"][0]["text"], "Technicien réseau");
    assert_eq!(ctx["omitted"], 2);
}

#[test]
fn export_import_moves_the_profile_to_a_new_instance() {
    let (_d, a) = open();
    let e = add(&a, "user", json!({"section": "goals", "label": "Objectif", "text": "Mention bien au bac"}));
    a.profile("lock", json!({"id": e["id"], "version": 1, "locked": true}), "user").unwrap();
    let gone = add(&a, "user", json!({"section": "interests", "text": "Jeux vidéo"}));
    a.profile("forget", json!({"id": gone["id"], "version": 1}), "user").unwrap();
    a.profile("configure", json!({"learning": false}), "user").unwrap();
    let data = a.profile("export", json!({}), "user").unwrap();
    assert!(data["markdown"].as_str().unwrap().contains("Mention bien au bac"));
    assert!(a.profile("import", json!({"data": data.clone()}), "claude").is_err());

    let (_d2, b) = open();
    let report = b.profile("import", json!({"data": data.clone()}), "user").unwrap();
    assert_eq!(report["imported"], 1);
    let list = b.profile("list", json!({}), "user").unwrap()["entries"].clone();
    assert_eq!(list[0]["locked"], true);
    assert_eq!(b.profile("history", json!({"id": e["id"]}), "user").unwrap()["history"].as_array().unwrap().len(), 2);
    assert_eq!(b.profile("settings", json!({}), "user").unwrap()["learning"], false);
    assert!(b.profile("add", json!({"section": "interests", "origin": "observed", "text": "jeux video", "confidence": 1, "source": "x"}), "claude").is_err());
    // Importing twice changes nothing.
    assert_eq!(b.profile("import", json!({"data": data}), "user").unwrap()["skipped"], 1);
}

#[test]
fn suggestion_requires_confirmation_and_preserves_privacy_and_versions() {
    let (_d, s) = open();
    let mut args = json!({"section":"goals","text":"Préparer un BTS","source":"Assistant local"});
    assert!(s.profile("acceptSuggestion", args.clone(), "user").is_err());
    args["confirm"] = json!(true);
    assert!(s.profile("acceptSuggestion", args.clone(), "codex").is_err());
    let saved = s.profile("acceptSuggestion", args.clone(), "user").unwrap();
    assert_eq!(saved["status"], "active");
    let history = s.profile("history", saved.clone(), "user").unwrap();
    let versions = history["history"].as_array().unwrap();
    assert!(versions.iter().any(|v| v["status"] == "proposed" && v["actor"] == "assistant"));
    assert!(versions.iter().any(|v| v["action"] == "confirm" && v["actor"] == "user"));
    let mut revision = saved.clone();
    revision["text"] = json!("Objectif révisé");
    revision["confirm"] = json!(true);
    let next = s.profile("acceptSuggestion", revision.clone(), "user").unwrap();
    assert!(s.profile("acceptSuggestion", revision, "user").is_err());
    let mut lock = next.clone();
    lock["locked"] = json!(true);
    let mut locked = s.profile("lock", lock, "user").unwrap();
    locked["confirm"] = json!(true);
    locked["text"] = json!("Modification interdite");
    assert!(s.profile("acceptSuggestion", locked.clone(), "user").is_err());
    s.profile("forget", locked, "user").unwrap();
    assert!(s.profile("acceptSuggestion", args.clone(), "user").is_err());
    s.profile("configure", json!({"shared":["methods"]}), "user").unwrap();
    args["text"] = json!("Ne pas partager");
    assert!(s.profile("acceptSuggestion", args, "user").is_err());
}
