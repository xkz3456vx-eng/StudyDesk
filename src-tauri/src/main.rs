#![cfg_attr(not(feature = "desktop"), allow(dead_code))]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod library;
mod office;
mod providers;
mod store;
use library::Library;
use serde_json::{Value, json};

#[cfg(feature = "desktop")]
mod ui {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tauri::Manager;
    type Shared = Arc<Mutex<Library>>;
    #[tauri::command]
    pub async fn desk(
        state: tauri::State<'_, Shared>,
        op: String,
        args: Value,
    ) -> Result<Value, String> {
        let lib = state.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            if op == "diagnose" {
                return Ok(providers::diagnose());
            }
            let locked = || lib.lock().map_err(|_| "Bibliothèque indisponible");
            let dialog = rfd::FileDialog::new();
            match op.as_str() {
                "backup" | "recover" => {
                    let Some(path) = dialog.pick_folder() else {
                        return Ok(json!(false));
                    };
                    let mut lib = locked()?;
                    if op == "backup" {
                        lib.backup(&path)
                    } else {
                        lib.recover(&path)
                    }
                }
                "import" => {
                    let Some(paths) = dialog
                        .add_filter("Documents", office::EXTENSIONS)
                        .pick_files()
                    else {
                        return Ok(json!([]));
                    };
                    let lib = locked()?;
                    let mut saved = vec![];
                    for path in paths {
                        let mut item = office::import_file(&path, &lib.dir.join("assets"))?;
                        item["kind"] = json!("resource");
                        item["parentId"] = args["parentId"].clone();
                        saved.push(lib.call("save", item)?)
                    }
                    Ok(json!(saved))
                }
                "exportHtml" | "exportSvg" => {
                    let svg = op == "exportSvg";
                    let title: String = args["title"]
                        .as_str()
                        .unwrap_or("Document")
                        .chars()
                        .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
                        .take(80)
                        .collect();
                    let dialog = if svg {
                        dialog.add_filter("SVG", &["svg"])
                    } else {
                        dialog.add_filter("Document", &["html", "docx", "odt", "pdf"])
                    };
                    let Some(file) = dialog
                        .set_file_name(format!("{title}.{}", if svg { "svg" } else { "html" }))
                        .save_file()
                    else {
                        return Ok(json!(false));
                    };
                    match file.extension().and_then(|s| s.to_str()) {
                        Some("svg") if svg => {
                            std::fs::write(file, args["svg"].as_str().ok_or("SVG invalide")?)
                                .map_err(|e| e.to_string())?
                        }
                        Some("html") if !svg => {
                            std::fs::write(file, args["html"].as_str().ok_or("Document invalide")?)
                                .map_err(|e| e.to_string())?
                        }
                        Some("docx" | "odt" | "pdf") if !svg => office::export_office(
                            args["officeHtml"].as_str().ok_or("Document invalide")?,
                            &file,
                        )?,
                        _ => return Err("Extension incorrecte".into()),
                    }
                    Ok(json!(true))
                }
                _ => locked()?.call(&op, args),
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
    pub fn run() {
        tauri::Builder::default()
            .setup(|app| {
                let lib =
                    Library::open(&app.path().app_data_dir()?).map_err(std::io::Error::other)?;
                app.manage(Arc::new(Mutex::new(lib)));
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![desk])
            .run(tauri::generate_context!())
            .expect("Démarrage impossible");
    }
}
#[cfg(feature = "desktop")]
fn main() {
    ui::run()
}

// Isolated test adapter. No server, no user library, never included in the desktop app.
#[cfg(not(feature = "desktop"))]
fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let lib = Library::open(tmp.path()).unwrap();
    for line in std::io::stdin().lines() {
        let v: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let result = lib.call(v["op"].as_str().unwrap(), v["args"].clone());
        println!("{}", json!(result));
    }
}
