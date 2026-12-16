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
}
