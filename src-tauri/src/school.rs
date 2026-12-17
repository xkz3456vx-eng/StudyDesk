//! Vie scolaire : connexions directes à École Directe et Pronote (docs/ecole.md).
//! Secrets dans le Trousseau uniquement ; `school.json` ne garde que des métadonnées,
//! `school-cache.json` les données lues (hors des sauvegardes de la bibliothèque).
use crate::ecoledirecte::{self, Ed, Login};
use crate::pronote;
use base64::Engine;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

type Result<T> = std::result::Result<T, String>;
const SERVICE: &str = "fr.studydesk.app.school";
const DAYS: i64 = 14;

/// Connexion École Directe en attente d'une réponse de l'élève (question ou code TOTP).
struct Pending {
    ed: Ed,
    identifiant: String,
    motdepasse: String,
    fa: Vec<Value>,
    rounds: u8,
}
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn ed_base() -> String {
    std::env::var("STUDYDESK_ED_BASE").ok().filter(|_| cfg!(test)).unwrap_or_else(|| ecoledirecte::BASE.to_owned())
}

// ---------- Trousseau ----------

fn entry(name: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, name).map_err(|_| "Trousseau macOS indisponible.".into())
}
fn put(name: &str, value: &str) -> Result<()> {
    entry(name)?.set_password(value).map_err(|_| "Impossible d’enregistrer dans le Trousseau macOS.".into())
}
fn get(name: &str) -> Result<Option<String>> {
    match entry(name)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("Lecture du Trousseau macOS refusée.".into()),
    }
}
fn forget(name: &str) {
    if let Ok(e) = entry(name) {
        let _ = e.delete_credential();
    }
}

// ---------- Fichiers ----------

fn file(root: &Path, name: &str) -> PathBuf {
    root.join(name)
}
fn read(root: &Path, name: &str) -> Value {
    fs::read(file(root, name)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({}))
}
fn write(root: &Path, name: &str, v: &Value) -> Result<()> {
    let tmp = file(root, &format!(".{name}.{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(&tmp, file(root, name)).map_err(|e| e.to_string())
}
fn set(root: &Path, name: &str, platform: &str, v: Value) -> Result<()> {
    let mut all = read(root, name);
    if v.is_null() {
        if let Some(o) = all.as_object_mut() {
            o.remove(platform);
        }
    } else {
        all[platform] = v;
    }
    write(root, name, &all)
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}
fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

fn save_data(root: &Path, platform: &str, student: &Value, lessons: Vec<Value>, homework: Vec<Value>, grades: Vec<Value>) -> Result<Value> {
    let at = now();
    let data = json!({"student": student, "lessons": lessons, "homework": homework, "grades": grades, "syncedAt": at});
    set(root, "school-cache.json", platform, data.clone())?;
    let mut conf = read(root, "school.json")[platform].clone();
    conf["lastSync"] = json!(at);
    conf["name"] = student["name"].clone();
    set(root, "school.json", platform, conf)?;
    Ok(json!({"state": "connected", "data": data}))
}

// ---------- École Directe ----------

fn ed_outcome(root: &Path, mut p: Pending, login: Login) -> Result<Value> {
    match login {
        Login::Connected { student_id, student } => {
            put("ed:password", &p.motdepasse)?;
            put("ed:fa", &Value::Array(p.fa.clone()).to_string())?;
            let mut conf = read(root, "school.json")["ed"].clone();
            conf["identifiant"] = json!(p.identifiant);
            set(root, "school.json", "ed", conf)?;
            let from = today();
            let sync_error = |part: &str, error: String| {
                format!("Connexion École Directe réussie. Échec de la synchronisation ({part}). {error}")
            };
            let lessons = p.ed.lessons(student_id, from, DAYS)
                .map_err(|error| sync_error("emploi du temps", error))?;
            let homework = p.ed.homework(student_id, from, DAYS)
                .map_err(|error| sync_error("devoirs", error))?;
            let grades = p.ed.grades(student_id)
                .map_err(|error| sync_error("notes", error))?;
            save_data(root, "ed", &student, lessons, homework, grades)
        }
        Login::Question { question, choices } => {
            if p.rounds >= 3 {
                return Err("École Directe pose encore une question après trois réponses acceptées. Connectez-vous une fois sur le site, puis réessayez.".into());
            }
            p.rounds += 1;
            let labels: Vec<&str> = choices.iter().map(|(l, _)| l.as_str()).collect();
            let out = json!({"state": "question", "question": question, "choices": labels});
            let values = choices.into_iter().map(|(_, v)| json!(v)).collect::<Vec<_>>();
            p.fa.push(json!({"pendingChoices": values}));
            *PENDING.lock().map_err(|_| "Connexion bloquée.")? = Some(p);
            Ok(out)
        }
        Login::Totp => {
            *PENDING.lock().map_err(|_| "Connexion bloquée.")? = Some(p);
            Ok(json!({"state": "totp"}))
        }
    }
}

fn take_pending() -> Result<Pending> {
    PENDING
        .lock()
        .map_err(|_| "Connexion bloquée.")?
        .take()
        .ok_or_else(|| "Aucune connexion École Directe en cours : recommencez.".into())
}

fn ed_login(root: &Path, identifiant: &str, motdepasse: &str, fa: Vec<Value>) -> Result<Value> {
    if identifiant.trim().is_empty() || motdepasse.is_empty() {
        return Err("Saisissez votre identifiant et votre mot de passe École Directe.".into());
    }
    let mut ed = Ed::new(&ed_base());
    let login = ed.login(identifiant.trim(), motdepasse, &fa)?;
    ed_outcome(root, Pending { ed, identifiant: identifiant.trim().to_owned(), motdepasse: motdepasse.to_owned(), fa, rounds: 0 }, login)
}

fn ed_answer(root: &Path, index: usize) -> Result<Value> {
    let mut p = take_pending()?;
    let choices = p.fa.pop().and_then(|v| v["pendingChoices"].as_array().cloned()).ok_or("Aucune question en attente : recommencez.")?;
    let choice = choices.get(index).and_then(Value::as_str).ok_or("Réponse inconnue.")?.to_owned();
    let (id, pw) = (p.identifiant.clone(), p.motdepasse.clone());
    let login = p.ed.answer(&id, &pw, &mut p.fa, &choice)?;
    ed_outcome(root, p, login)
}

fn ed_totp(root: &Path, code: &str) -> Result<Value> {
    let mut p = take_pending()?;
    let (id, pw) = (p.identifiant.clone(), p.motdepasse.clone());
    let login = p.ed.totp(&id, &pw, code.trim())?;
    ed_outcome(root, p, login)
}

fn ed_sync(root: &Path) -> Result<Value> {
    let id = read(root, "school.json")["ed"]["identifiant"].as_str().map(str::to_owned).ok_or("École Directe n’est pas connecté.")?;
    let pw = get("ed:password")?.ok_or("Mot de passe absent du Trousseau : reconnectez École Directe.")?;
    let fa: Vec<Value> = get("ed:fa")?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    ed_login(root, &id, &pw, fa)
}

// ---------- Pronote ----------

fn pronote_fetch(root: &Path, mut s: pronote::Session) -> Result<Value> {
    let from = today();
    let student = s.student();
    let lessons = s.lessons(from, DAYS)?;
    let homework = s.homework(from, DAYS)?;
    let grades = s.grades()?;
    save_data(root, "pronote", &student, lessons, homework, grades)
}

fn uuid() -> Result<String> {
    if let Some(u) = get("pronote:uuid")? {
        return Ok(u);
    }
    let u = uuid::Uuid::new_v4().to_string();
    put("pronote:uuid", &u)?;
    Ok(u)
}

fn pronote_connected(root: &Path, s: pronote::Session, url: String, login: String, token: String) -> Result<Value> {
    put("pronote:token", &token)?;
    put("pronote:login", &login)?;
    set(root, "school.json", "pronote", json!({"url": url}))?;
    pronote_fetch(root, s)
}

/// Lit le QR code d'une image (capture d'écran collée ou fichier).
pub fn read_qr(image: &[u8]) -> Result<Value> {
    let img = image::load_from_memory(image).map_err(|_| "Image illisible : collez une capture PNG ou JPEG du QR code.".to_owned())?;
    let mut prepared = rqrr::PreparedImage::prepare(img.to_luma8());
    let grids = prepared.detect_grids();
    let grid = grids.first().ok_or("Aucun QR code trouvé dans l’image. Capturez le QR code en entier, bien net.")?;
    let (_, text) = grid.decode().map_err(|_| "QR code abîmé ou incomplet : refaites la capture.".to_owned())?;
    serde_json::from_str(&text).map_err(|_| "Ce QR code n’est pas un QR code de connexion Pronote.".into())
}

fn pin_arg(args: &Value) -> Option<String> {
    args["pin"].as_str().map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned)
}

// ---------- Opérations ----------

pub fn call(root: &Path, op: &str, args: Value) -> Result<Value> {
    let s = |k: &str| args[k].as_str().unwrap_or("").to_owned();
    match op {
        "status" => Ok(json!({"accounts": read(root, "school.json"), "data": read(root, "school-cache.json")})),
        "edLogin" => {
            // Une nouvelle connexion repart de zéro : les anciennes réponses restent valables.
            let fa = get("ed:fa")?.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default();
            ed_login(root, &s("identifiant"), &s("motdepasse"), fa)
        }
        "edAnswer" => ed_answer(root, args["choice"].as_u64().ok_or("Choisissez une réponse.")? as usize),
        "edTotp" => ed_totp(root, &s("code")),
        "edCancel" => {
            PENDING.lock().map_err(|_| "Connexion bloquée.")?.take();
            Ok(json!(true))
        }
        "pronoteQr" => {
            let bytes = base64::engine::general_purpose::STANDARD.decode(s("image")).map_err(|_| "Image illisible.".to_owned())?;
            let pin = s("pin");
            if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
                return Err("Saisissez le code à 4 chiffres choisi dans Pronote.".into());
            }
            let qr = read_qr(&bytes)?;
            let (session, url, login, token) = pronote::qr_login(&qr, &pin, &uuid()?)?;
            pronote_connected(root, session, url, login, token)
        }
        "pronoteLogin" => {
            let url = s("url");
            pronote::check_url(&url)?;
            if s("identifiant").trim().is_empty() || s("motdepasse").is_empty() {
                return Err("Saisissez votre identifiant et votre mot de passe Pronote.".into());
            }
            let (session, url, login, token) =
                pronote::password_login(url.trim(), s("identifiant").trim(), &s("motdepasse"), &uuid()?, pin_arg(&args).as_deref())?;
            pronote_connected(root, session, url, login, token)
        }
        "sync" => match s("platform").as_str() {
            "ed" => ed_sync(root),
            "pronote" => {
                let url = read(root, "school.json")["pronote"]["url"].as_str().map(str::to_owned).ok_or("Pronote n’est pas connecté.")?;
                let login = get("pronote:login")?.ok_or("Connexion Pronote absente du Trousseau : reconnectez Pronote.")?;
                let token = get("pronote:token")?.ok_or("Connexion Pronote absente du Trousseau : reconnectez Pronote.")?;
                let (session, next) = pronote::token_login(&url, &login, &token, &uuid()?, pin_arg(&args).as_deref())?;
                put("pronote:token", &next)?;
                pronote_fetch(root, session)
            }
            _ => Err("Plateforme inconnue.".into()),
        },
        "disconnect" => {
            let platform = s("platform");
            match platform.as_str() {
                "ed" => {
                    forget("ed:password");
                    forget("ed:fa");
                    PENDING.lock().map_err(|_| "Connexion bloquée.")?.take();
                }
                "pronote" => {
                    forget("pronote:token");
                    forget("pronote:login");
                }
                _ => return Err("Plateforme inconnue.".into()),
            }
            set(root, "school.json", &platform, Value::Null)?;
            set(root, "school-cache.json", &platform, Value::Null)?;
            Ok(json!(true))
        }
        _ => Err(format!("Opération inconnue : school.{op}")),
    }
}

#[cfg(test)]
#[path = "school_tests.rs"]
mod tests;
