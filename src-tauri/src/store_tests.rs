use super::*;
use tempfile::tempdir;

fn memory() -> Store {
    Store::open(Path::new(":memory:")).unwrap()
}

#[test]
fn hierarchy_persists_across_restarts() {
    let root = tempdir().unwrap();
    let path = root.path().join("cours.sqlite");
    let store = Store::open(&path).unwrap();
    let notebook = store
        .call(
            "save",
            json!({"kind":"subject","title":"Mathématiques","year":"2026–2027"}),
        )
        .unwrap();
    let chapter = store
        .call(
            "save",
            json!({"kind":"chapter","title":"Analyse","parentId":notebook["id"]}),
        )
        .unwrap();
    let lesson = store
        .call(
            "save",
            json!({"kind":"lesson","title":"Fonctions","parentId":chapter["id"]}),
        )
        .unwrap();
    let exercise=store.call("save",json!({"kind":"exercise","title":"Numéro 9","parentId":lesson["id"],
            "due":"2028-02-29","done":true,"meta":{"page":48,"related":[lesson["id"]]},"content":"<p>Calcul</p>"})).unwrap();
    let renamed = store
        .call(
            "save",
            json!({"id":lesson["id"],"version":1,"title":"Fonctions affines"}),
        )
        .unwrap();
    assert_eq!(renamed["parentId"], chapter["id"]);
    drop(store);
    let next = Store::open(&path).unwrap();
    assert_eq!(
        next.call("list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(next.call("read", exercise.clone()).unwrap(), exercise);
    assert_eq!(next.call("version", lesson.clone()).unwrap(), lesson);
    assert_eq!(next.call("read", lesson).unwrap(), renamed);
    next.check().unwrap();
}

#[test]
fn french_fts_matches_visible_text_and_tracks_updates() {
    let db = memory();
    let mut note = db
        .call(
            "save",
            json!({"kind":"note","title":"Chimie",
       "content":"<p class='secret'>L’eau &amp; les <b>éléments</b></p>"}),
        )
        .unwrap();
    let find = |query: &str| db.call("search", json!({"query":query})).unwrap();
    let mut summary = note.clone();
    summary.as_object_mut().unwrap().remove("content");
    assert_eq!(find("ÉLÉM chim"), json!([summary]));
    assert_eq!(find("eau elem"), json!([summary]));
    assert_eq!(find("secret"), json!([]));
    assert_eq!(find("(\"*)"), json!([]));
    assert_eq!(find("chim OR \"eau\""), json!([]));
    note["title"] = json!("Physique");
    note["content"] = json!("<h2>Vitesse</h2>");
    let edit = db.call("save", note).unwrap();
    assert_eq!(find("eau"), json!([]));
    assert_eq!(find("chim"), json!([]));
    assert_eq!(find("vit")[0]["id"], edit["id"]);
    let history = db.call("history", edit).unwrap();
    assert_eq!(history[0]["version"], 2);
    assert_eq!(history[1], summary);
    assert!(history[0].get("content").is_none());
}

#[test]
fn concurrent_edit_requires_current_version() {
    let root = tempdir().unwrap();
    let path = root.path().join("shared.db");
    let a = Store::open(&path).unwrap();
    let b = Store::open(&path).unwrap();
    let card = a
        .call("save", json!({"kind":"card","title":"Question"}))
        .unwrap();
    let answer = b
        .call(
            "save",
            json!({"id":card["id"],"version":1,"content":"Réponse"}),
        )
        .unwrap();
    assert!(
        a.call("save", card.clone())
            .unwrap_err()
            .contains("version")
    );
    assert!(a.call("trash", card.clone()).is_err());
    assert!(
        a.call("save", json!({"id":card["id"],"title":"Essai"}))
            .is_err()
    );
    assert_eq!(a.call("read", card.clone()).unwrap(), answer);
    assert_eq!(
        a.call("history", card).unwrap().as_array().unwrap().len(),
        2
    );
    assert_eq!(a.call("save", answer).unwrap()["version"], 3);
}

#[test]
fn restore_tree_excludes_older_deletions() {
    let db = memory();
    let folder = db
        .call("save", json!({"kind":"subject","title":"Biologie"}))
        .unwrap();
    let lesson = db
        .call(
            "save",
            json!({"kind":"lesson","title":"Cellule","parentId":folder["id"]}),
        )
        .unwrap();
    let child = db
        .call(
            "save",
            json!({"kind":"note","title":"Cytoplasme","parentId":lesson["id"]}),
        )
        .unwrap();
    let card = db
        .call(
            "save",
            json!({"kind":"card","title":"Mitose","parentId":lesson["id"]}),
        )
        .unwrap();
    let old = db.call("trash", card).unwrap();
    let recent = db.call("trash", folder).unwrap();
    assert!(
        db.call("list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["deleted"] == true)
    );
    assert_eq!(
        db.call("search", json!({"query":"cyto"})).unwrap(),
        json!([])
    );
    assert!(db.call("restore", old.clone()).is_err());
    assert!(
        db.call("save", db.call("read", child.clone()).unwrap())
            .is_err()
    );
    assert!(
        db.call(
            "save",
            json!({"kind":"note","title":"Essai","parentId":child["id"]})
        )
        .is_err()
    );
    db.call("restore", recent).unwrap();
    assert_eq!(
        db.call("search", json!({"query":"cyto"})).unwrap()[0]["version"],
        3
    );
    assert_eq!(db.call("read", old.clone()).unwrap(), old);
    assert_eq!(db.call("restore", old).unwrap()["deleted"], false);
    assert_eq!(db.call("version", child.clone()).unwrap(), child);
}

#[test]
fn invalid_documents_and_cycles_are_atomic() {
    let db = memory();
    let note = json!({"kind":"note","title":"Étude"});
    for (key, value) in [
        ("title", json!(" ")),
        ("parentId", json!("absent")),
        ("kind", json!("unknown")),
        ("due", json!("2025-02-29")),
        ("done", json!(1)),
        ("meta", json!([])),
        ("content", json!(false)),
    ] {
        let mut bad = note.clone();
        bad[key] = value;
        assert!(db.call("save", bad).is_err());
    }
    assert_eq!(db.call("list", Value::Null).unwrap(), json!([]));
    let parent = db.call("save", note).unwrap();
    let child = db
        .call(
            "save",
            json!({"kind":"note","title":"Étude","parentId":parent["id"]}),
        )
        .unwrap();
    for target in [&parent, &child] {
        let mut moved = parent.clone();
        moved["parentId"] = target["id"].clone();
        assert!(db.call("save", moved).unwrap_err().contains("boucle"));
    }
    assert!(db.call("snapshot", Value::Null).is_err());
    assert!(
        db.call("version", json!({"id":parent["id"],"version":2}))
            .is_err()
    );
    assert_eq!(db.call("read", parent.clone()).unwrap(), parent);
}

#[test]
fn snapshot_includes_wal_and_historical_assets_and_never_overwrites() {
    let root = tempdir().unwrap();
    let backup = root.path().join("sauvegarde.sqlite");
    let db = Store::open(&root.path().join("actif.sqlite")).unwrap();
    let note=db.call("save",json!({"kind":"resource","title":"Manuel","meta":{"asset":"original.odt","pdf":"ancien.pdf"}})).unwrap();
    let edit=db.call("save",json!({"id":note["id"],"version":1,"content":"Théorème","meta":{"asset":"original.odt","pdf":"nouveau.pdf"}})).unwrap();
    db.snapshot(&backup).unwrap();
    db.call("trash", edit.clone()).unwrap();
    assert!(db.snapshot(&backup).is_err());
    drop(db);
    let restored = Store::open_read_only(&backup).unwrap();
    restored.check().unwrap();
    assert_eq!(
        restored.assets().unwrap(),
        ["ancien.pdf", "nouveau.pdf", "original.odt"]
    );
    assert_eq!(restored.call("read", note.clone()).unwrap(), edit);
    assert_eq!(restored.call("version", note.clone()).unwrap(), note);
    assert_eq!(
        restored.call("search", json!({"query":"theo"})).unwrap()[0]["id"],
        note["id"]
    );
    for op in ["save", "trash", "restore"] {
        assert!(restored.call(op, edit.clone()).is_err());
    }
    assert!(
        restored
            .snapshot(&root.path().join("copie.sqlite"))
            .is_err()
    );
}

#[test]
fn foreign_database_not_modified() {
    let root = tempdir().unwrap();
    let path = root.path().join("autre.sqlite");
    let other = Connection::open(&path).unwrap();
    other
        .execute_batch("CREATE TABLE autre (i INTEGER)")
        .unwrap();
    drop(other);
    let original = std::fs::read(&path).unwrap();
    assert!(Store::open(&path).is_err());
    assert!(Store::open_read_only(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
}
