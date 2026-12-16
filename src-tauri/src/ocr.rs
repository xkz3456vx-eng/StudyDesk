//! Une page explicitement approuvée, un processus local, aucun fournisseur de secours.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Cursor, Read, Seek, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;
use wait_timeout::ChildExt;

const WORKER: &str = include_str!("paddle_ocr.py");
const MISSING: &str = "PaddleOCR-VL n’est pas préparé sur cet ordinateur. Lancez npm run ocr:prepare depuis le projet.";
const INVALID: &str = "Image de la page illisible ou trop grande.";
const FAILED: &str = "Échec de PaddleOCR-VL. Vérifiez les modèles locaux et la mémoire disponible.";
static BUSY: Mutex<()> = Mutex::new(());

#[derive(Deserialize)]
struct Block {
    kind: String,
    text: String,
}

fn blocks(data: &[u8]) -> Result<Value, String> {
    let output: Vec<Block> = serde_json::from_slice(data).map_err(|_| FAILED)?;
    if output.len() > 2000
        || output
            .iter()
            .any(|b| b.kind.len() > 80 || b.text.contains('\0'))
    {
        return Err(FAILED.into());
    }
    let list: Vec<_> = output
        .into_iter()
        .filter(|b| !b.text.trim().is_empty())
        .map(|b| json!({"kind":b.kind,"text":b.text.trim()}))
        .collect();
    if list.is_empty() {
        return Err("Aucun texte reconnu. Essayez une photo plus nette et bien cadrée.".into());
    }
    Ok(Value::Array(list))
}

fn local(image: &[u8]) -> Result<Value, String> {
    let _guard = BUSY
        .try_lock()
        .map_err(|_| "Une reconnaissance est déjà en cours.")?;
    let root = std::env::home_dir()
        .ok_or(MISSING)?
        .join(".studydesk/ocr-v1.8");
    let python = root.join("venv/bin/python");
    let cache = root.join("cache");
    if !python.is_file() || !cache.join("ready").is_file() {
        return Err(MISSING.into());
    }
    let work = tempfile::tempdir().map_err(|_| FAILED)?;
    // Fichiers anonymes pour éviter les blocages de tubes et les chemins de documents.
    let mut input = tempfile::tempfile().map_err(|_| FAILED)?;
    input
        .write_all(image)
        .and_then(|_| input.rewind())
        .map_err(|_| FAILED)?;
    let mut output = tempfile::tempfile().map_err(|_| FAILED)?;
    let mut child = Command::new(python)
        .env_clear()
        .current_dir(work.path())
        .env("HOME", work.path())
        .env("TMPDIR", work.path())
        .env("PATH", "/usr/bin:/bin")
        .env("PADDLE_PDX_CACHE_HOME", cache)
        .env("PADDLE_PDX_DISABLE_MODEL_SOURCE_CHECK", "True")
        .env("HF_HUB_OFFLINE", "1")
        .env("HF_HUB_DISABLE_TELEMETRY", "1")
        .env("TRANSFORMERS_OFFLINE", "1")
        .args(["-I", "-B", "-c", WORKER])
        .stdin(input)
        .stdout(output.try_clone().map_err(|_| FAILED)?)
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FAILED)?;
    match child.wait_timeout(Duration::from_secs(300)) {
        Ok(Some(status)) if status.success() => (),
        Ok(Some(_)) => return Err(FAILED.into()),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Reconnaissance interrompue après cinq minutes.".into());
        }
    }
    let mut data = Vec::new();
    output.rewind().map_err(|_| FAILED)?;
    output
        .take(1_000_001)
        .read_to_end(&mut data)
        .map_err(|_| FAILED)?;
    if data.len() > 1_000_000 {
        return Err("Résultat OCR trop volumineux.".into());
    }
    blocks(&data)
}

pub fn recognize(author: &str, args: &Value) -> Result<Value, String> {
    if author != "user" || args["consent"] != true || args["model"] != "PaddleOCR-VL-1.8" {
        return Err("L’accord de l’élève est requis pour chaque page.".into());
    }
    let encoded = args["jpeg"]
        .as_str()
        .filter(|s| s.len() <= 12_000_000)
        .ok_or(INVALID)?;
    let bytes = STANDARD.decode(encoded).map_err(|_| INVALID)?;
    let (width, height) =
        image::ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::Jpeg)
            .into_dimensions()
            .map_err(|_| INVALID)?;
    if !(1..=2400).contains(&width) || !(1..=2400).contains(&height) {
        return Err(INVALID.into());
    }
    local(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consent_is_required_and_agents_cannot_run_ocr() {
        let mut args = json!({"model":"PaddleOCR-VL-1.8","jpeg":""});
        assert!(recognize("user", &args).unwrap_err().contains("accord"));
        args["consent"] = json!(true);
        for agent in ["claude", "codex"] {
            assert!(recognize(agent, &args).unwrap_err().contains("accord"));
        }
        assert_eq!(recognize("user", &args).unwrap_err(), INVALID);
        args["model"] = json!("autre");
        assert!(recognize("user", &args).unwrap_err().contains("accord"));
    }
    #[test]
    fn no_text_or_bad_output_is_an_error() {
        assert!(blocks(b"[]").is_err());
        assert_eq!(blocks(b"not-json").unwrap_err(), FAILED);
        let sample = json!([{"kind":"text","text":"  Résumé "},{"kind":"text","text":" "},{"kind":"text","text":"Fin"}]);
        let result = blocks(sample.to_string().as_bytes()).unwrap();
        assert_eq!(result[0]["text"], "Résumé");
        assert_eq!(result[1]["text"], "Fin");
    }
}
