//! Lot séquentiel. Les conversions et les copies se font hors verrou.
//! Seul le sélecteur natif fournit les chemins.
use crate::{Library, office};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;

pub fn batch(
    library: &Mutex<Library>,
    paths: impl IntoIterator<Item = PathBuf>,
    parent: &Value,
) -> Result<Value, String> {
    let locked = || library.lock().map_err(|_| "Bibliothèque indisponible.");
    let dir = locked()?.dir.clone();
    let assets = dir.join("assets");
    let mut first_id = Value::Null;
    let mut count = 0;
    let mut failed = vec![];
    let mut warnings = vec![];
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut item = match office::import_file(&path, &assets) {
            Ok(item) => item,
            Err(_) => {
                failed.push(name.into_owned());
                continue;
            }
        };
        item["kind"] = json!("resource");
        item["parentId"] = parent.clone();
        let lib = locked()?;
        if lib.dir != dir {
            return Err(format!(
                "Import interrompu après restauration. {count} document(s) enregistré(s) dans la bibliothèque précédente."
            ));
        }
        let saved = lib.call("save", item).map_err(|_| {
            format!(
                "Impossible d’enregistrer « {name} ». Import interrompu après {count} document(s)."
            )
        })?;
        if count == 0 {
            first_id = saved["id"].clone();
        }
        if !saved["meta"]["warning"].is_null() {
            warnings.push(name.into_owned());
        }
        count += 1;
    }
    // Ne pas conserver ni transférer tous les aperçus (jusqu’à un Mio chacun).
    Ok(json!({"count":count, "firstId":first_id, "failed":failed, "warnings":warnings}))
}

pub fn editable_copy(library: &Mutex<Library>, args: &Value) -> Result<Value, String> {
    let locked = || library.lock().map_err(|_| "Bibliothèque indisponible.");
    let source = |lib: &Library| -> Result<Value, String> {
        if lib.author != "user" {
            return Err("Copie réservée à l’élève.".into());
        }
        let doc = lib.call("read", json!({"id":args["id"]}))?;
        if doc["kind"] != "resource" || doc["deleted"] != false || doc["version"] != args["version"]
        {
            return Err("Ressource indisponible ou modifiée. Rouvrez le document.".into());
        }
        Ok(doc)
    };
    let (dir, doc) = {
        let lib = locked()?;
        (lib.dir.clone(), source(&lib)?)
    };
    let name = doc["meta"]["asset"].as_str().ok_or("Original absent.")?;
    if !crate::library::valid_asset(name)
        || !matches!(
            name.split_once('.').map(|(_, ext)| ext),
            Some("docx" | "odt" | "rtf")
        )
    {
        return Err("Seuls les fichiers Word, ODT et RTF sont modifiables.".into());
    }
    let path = dir.join("assets").join(name);
    if !path.symlink_metadata().is_ok_and(|m| m.is_file())
        || crate::library::digest(&path)? != name[..64]
    {
        return Err("Original absent ou altéré.".into());
    }
    let html = office::editable_html(&path)?;
    let lib = locked()?;
    if lib.dir != dir || source(&lib)?["meta"]["asset"] != name {
        return Err("La bibliothèque a changé. Rouvrez la ressource.".into());
    }
    let title: String = doc["title"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .take(250)
        .collect();
    let saved = lib.call(
        "save",
        json!({
            "kind":"lesson", "title":format!("{title} — copie"), "parentId":doc["parentId"],
            "content":html, "meta":{"private":true,"originalId":doc["id"]}
        }),
    )?;
    Ok(saved["id"].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn mixed_batch_keeps_valid_files_and_returns_only_a_summary() {
        let root = tempfile::tempdir().unwrap();
        let library = Mutex::new(Library::open(root.path()).unwrap());
        let subject = library
            .lock()
            .unwrap()
            .call("save", json!({"title":"Histoire","kind":"subject"}))
            .unwrap();
        let mut paths = vec![];
        for i in 0..300 {
            let path = root.path().join(format!("Leçon {i}.txt"));
            fs::write(&path, format!("Texte du cours {i}")).unwrap();
            paths.push(path);
        }
        paths.insert(12, root.path().join("Absent.pdf"));
        let svg = root.path().join("Figure.svg");
        fs::write(&svg, "<svg/>").unwrap();
        paths.push(svg);
        let report = batch(&library, paths, &subject["id"]).unwrap();
        assert_eq!(report["count"], 301);
        assert_eq!(report["failed"], json!(["Absent.pdf"]));
        assert_eq!(report["warnings"], json!(["Figure.svg"]));
        assert!(!report.to_string().contains("Texte du cours"));
        let lib = library.lock().unwrap();
        let first = lib.call("read", json!({"id":report["firstId"]})).unwrap();
        assert_eq!(first["title"], "Leçon 0");
        assert_eq!(first["parentId"], subject["id"]);
        let items = lib.call("list", json!({})).unwrap();
        assert_eq!(items.as_array().unwrap().len(), 302);
        let last = items
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["title"] == "Leçon 299")
            .unwrap();
        let asset = lib
            .dir
            .join("assets")
            .join(last["meta"]["asset"].as_str().unwrap());
        assert_eq!(fs::read_to_string(asset).unwrap(), "Texte du cours 299");
    }

    #[test]
    fn restoration_stops_the_whole_batch() {
        let root = tempfile::tempdir().unwrap();
        let library = Mutex::new(Library::open(root.path()).unwrap());
        let path = root.path().join("Source.txt");
        fs::write(&path, "Test").unwrap();
        let backup = library.lock().unwrap().backup(root.path()).unwrap();
        let paths = (0..2).map(|i| {
            if i == 1 {
                library
                    .lock()
                    .unwrap()
                    .recover(std::path::Path::new(backup.as_str().unwrap()))
                    .unwrap();
            }
            path.clone()
        });
        assert!(
            batch(&library, paths, &Value::Null)
                .unwrap_err()
                .contains("restauration")
        );
        assert_eq!(
            library.lock().unwrap().call("list", json!({})).unwrap(),
            json!([])
        );
    }

    #[test]
    fn copy_rejects_stale_and_altered_files() {
        let root = tempfile::tempdir().unwrap();
        let library = Mutex::new(Library::open(root.path()).unwrap());
        let dir = library.lock().unwrap().dir.clone();
        let assets = dir.join("assets");
        fs::create_dir_all(&assets).unwrap();
        let asset = format!("{}.odt", "a".repeat(64));
        let item = json!({"meta":{"asset":asset}});
        let doc = library
            .lock()
            .unwrap()
            .call(
                "save",
                json!({"kind":"resource","title":"Test","meta":item["meta"]}),
            )
            .unwrap();
        assert!(
            editable_copy(&library, &json!({"id":doc["id"]}))
                .unwrap_err()
                .contains("modifiée")
        );
        fs::write(
            dir.join("assets")
                .join(doc["meta"]["asset"].as_str().unwrap()),
            b"Partiel",
        )
        .unwrap();
        assert!(
            editable_copy(&library, &doc)
                .unwrap_err()
                .contains("altéré")
        );
    }

    #[test]
    #[ignore = "Nécessite le moteur LibreOfficeKit"]
    fn libreoffice_edit_copy() {
        let root = tempfile::tempdir().unwrap();
        let library = Mutex::new(Library::open(root.path()).unwrap());
        for ext in ["docx", "odt", "rtf"] {
            let file = root.path().join(format!("Cours.{ext}"));
            if ext == "rtf" {
                fs::write(&file, r"{\rtf1\ansi Exemple de texte}").unwrap();
            } else {
                office::export_office(
                    "<h1>Exemple</h1><p>École</p><table><tr><td>Valeur</td></tr></table>",
                    &file,
                )
                .unwrap();
            }
            let original = fs::read(&file).unwrap();
            let report = batch(&library, [file], &Value::Null).unwrap();
            let doc = library
                .lock()
                .unwrap()
                .call("read", json!({"id":report["firstId"]}))
                .unwrap();
            let id = editable_copy(&library, &doc).unwrap();
            let lib = library.lock().unwrap();
            let mut copy = lib.call("read", json!({"id":id})).unwrap();
            let html = copy["content"].as_str().unwrap();
            assert!(
                html.contains("Exemple")
                    && !html.contains("style=")
                    && !html.contains("LibreOffice")
            );
            if ext != "rtf" {
                assert!(
                    html.contains("École") && html.contains("<table>") && html.contains("Valeur"),
                    "{html}"
                );
            }
            assert_eq!(copy["meta"]["originalId"], doc["id"]);
            assert_eq!(copy["meta"]["private"], true);
            copy["content"] = json!(format!("{html}<p>Correction</p>"));
            let edited = lib.call("save", copy).unwrap();
            let dest = root.path().join("Sortie.odt");
            office::export_office(edited["content"].as_str().unwrap(), &dest).unwrap();
            assert!(office::editable_html(&dest).unwrap().contains("Correction"));
            assert_eq!(
                fs::read(
                    lib.dir
                        .join("assets")
                        .join(doc["meta"]["asset"].as_str().unwrap())
                )
                .unwrap(),
                original
            );
        }
    }
}
