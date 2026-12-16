#![cfg_attr(not(feature = "desktop"), allow(dead_code))]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod connect;
mod ecoledirecte;
mod library;
mod office;
mod profile;
mod pronote;
mod providers;
mod school;
mod store;
mod tutor;
use library::Library;
use serde_json::{Value, json};

/// Line protocol shared by the MCP server and the tests: one `{"op","args"}`
/// JSON request per line on stdin, one `{"Ok":…}` or `{"Err":…}` per line on stdout.
/// `--library` is the application data folder, `--author` who acts (user, claude, codex).
fn engine(args: &[String]) -> Result<(), String> {
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let mut scratch = None;
    let root = match flag("--library") {
        Some(path) if std::path::Path::new(&path).is_absolute() => std::path::PathBuf::from(path),
        Some(_) => return Err("--library exige un chemin absolu.".into()),
        // Without a library the test adapter works on a temporary one, deleted on exit.
        None if cfg!(not(feature = "desktop")) => {
            let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
            let path = dir.path().to_owned();
            scratch = Some(dir);
            path
        }
        None => return Err("--library est requis.".into()),
    };
    let mut lib = Library::open(&root)?;
    lib.author = flag("--author").unwrap_or_else(|| "user".into());
    if !matches!(lib.author.as_str(), "user" | "claude" | "codex") {
        return Err("--author vaut user, claude ou codex.".into());
    }
    for line in std::io::stdin().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let reply = serde_json::from_str::<Value>(&line)
            .map_err(|_| "Requête JSON invalide.".to_owned())
            .and_then(|v| lib.call(v["op"].as_str().unwrap_or_default(), v["args"].clone()));
        println!("{}", json!(reply));
    }
    drop(scratch);
    Ok(())
}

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
            // AI connections can take minutes: never hold the library lock meanwhile.
            if op == "ai.send" {
                let request = crate::tutor::Request::prepare(&*locked()?, &args)?;
                return request.send();
            }
            if op == "ai.preview" {
                return locked()?.call(&op, args);
            }
            if let Some(ai) = op.strip_prefix("ai.") {
                let root = locked()?.root.clone();
                return connect::call(&root, ai, args);
            }
            if let Some(op) = op.strip_prefix("school.") {
                let root = locked()?.root.clone();
                return school::call(&root, op, args);
            }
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
                    let mut saved = vec![];
                    for path in paths {
                        // Convert without the library lock: LibreOffice can run for up
                        // to 60 s and autosave must not wait behind it.
                        let dir = locked()?.dir.clone();
                        let mut item = office::import_file(&path, &dir.join("assets"))?;
                        item["kind"] = json!("resource");
                        item["parentId"] = args["parentId"].clone();
                        let lib = locked()?;
                        if lib.dir != dir {
                            return Err("La bibliothèque a été restaurée pendant l’import".into());
                        }
                        saved.push(lib.call("save", item)?)
                    }
                    Ok(json!(saved))
                }
                "profileExport" => {
                    let data = locked()?.call("profile.export", json!({}))?;
                    let Some(file) = dialog
                        .add_filter("Profil StudyDesk", &["json"])
                        .set_file_name("Profil StudyDesk.json")
                        .save_file()
                    else {
                        return Ok(json!(false));
                    };
                    let text = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
                    std::fs::write(file, text).map_err(|e| e.to_string())?;
                    Ok(json!(true))
                }
                "profileImport" => {
                    let Some(file) = dialog.add_filter("Profil StudyDesk", &["json"]).pick_file() else {
                        return Ok(json!(false));
                    };
                    if std::fs::metadata(&file).map_err(|e| e.to_string())?.len() > 20_000_000 {
                        return Err("Fichier de profil trop volumineux.".into());
                    }
                    let data: Value = serde_json::from_slice(&std::fs::read(file).map_err(|e| e.to_string())?)
                        .map_err(|_| "Fichier de profil illisible.")?;
                    locked()?.call("profile.import", json!({ "data": data }))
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
    // French replacement for Tauri's default English menu. The Edit items are
    // required on macOS for copy, paste and undo shortcuts inside the WebView.
    fn menu(app: &tauri::AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
        use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as P, Submenu};
        let name = "StudyDesk AI";
        Menu::with_items(
            app,
            &[
                &Submenu::with_items(
                    app,
                    name,
                    true,
                    &[
                        &P::about(app, Some(&format!("À propos de {name}")), None)?,
                        &P::separator(app)?,
                        &P::hide(app, Some(&format!("Masquer {name}")))?,
                        &P::hide_others(app, Some("Masquer les autres"))?,
                        &P::show_all(app, Some("Tout afficher"))?,
                        &P::separator(app)?,
                        // Not PredefinedMenuItem::quit: tao terminates the process without
                        // any event, which would drop edits that are not saved yet.
                        &MenuItem::with_id(
                            app,
                            "quit",
                            format!("Quitter {name}"),
                            true,
                            Some("CmdOrCtrl+Q"),
                        )?,
                    ],
                )?,
                &Submenu::with_items(
                    app,
                    "Édition",
                    true,
                    &[
                        &P::undo(app, Some("Annuler"))?,
                        &P::redo(app, Some("Rétablir"))?,
                        &P::separator(app)?,
                        &P::cut(app, Some("Couper"))?,
                        &P::copy(app, Some("Copier"))?,
                        &P::paste(app, Some("Coller"))?,
                        &P::select_all(app, Some("Tout sélectionner"))?,
                    ],
                )?,
                &Submenu::with_items(
                    app,
                    "Présentation",
                    true,
                    &[&P::fullscreen(app, Some("Plein écran"))?],
                )?,
                &Submenu::with_items(
                    app,
                    "Fenêtre",
                    true,
                    &[
                        &P::minimize(app, Some("Réduire"))?,
                        &P::maximize(app, Some("Agrandir"))?,
                        &P::separator(app)?,
                        &P::close_window(app, Some("Fermer la fenêtre"))?,
                    ],
                )?,
            ],
        )
    }
    pub fn run() {
        tauri::Builder::default()
            .menu(menu)
            .on_menu_event(|app, event| {
                if event.id() == "quit" {
                    match app.get_webview_window("main") {
                        Some(window) => {
                            let _ = window.close();
                        }
                        None => app.exit(0),
                    }
                }
            })
            .setup(|app| {
                // STUDYDESK_LIBRARY points the app at a separate test library.
                // The PDF viewer only reads assets under the application data folder.
                let root = match std::env::var_os("STUDYDESK_LIBRARY") {
                    Some(path) => std::path::PathBuf::from(path),
                    None => app.path().app_data_dir()?,
                };
                let lib = Library::open(&root).map_err(std::io::Error::other)?;
                app.manage(Arc::new(Mutex::new(lib)));
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![desk])
            .build(tauri::generate_context!())
            .expect("Démarrage impossible")
            .run(|app, event| {
                // Any other exit request is routed through the window close event,
                // which flushes pending edits; once the window is destroyed after
                // saving, the next exit request goes through.
                if let tauri::RunEvent::ExitRequested { api, code: None, .. } = event
                    && let Some(window) = app.get_webview_window("main")
                {
                    api.prevent_exit();
                    let _ = window.close();
                }
            });
    }
}
fn run_engine(args: &[String]) {
    if let Err(e) = engine(args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "desktop")]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--engine") {
        run_engine(&args)
    } else {
        ui::run()
    }
}

// Test build without the window: the same engine, on a temporary library by default.
#[cfg(not(feature = "desktop"))]
fn main() {
    run_engine(&std::env::args().collect::<Vec<_>>())
}
