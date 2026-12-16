use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tempfile::{NamedTempFile, TempDir};
use url::Url;
use wait_timeout::ChildExt;

pub const EXTENSIONS: &[&str] = &[
    "pdf", "png", "jpg", "jpeg", "heic", "svg", "txt", "md", "markdown", "csv", "docx", "odt",
    "rtf", "pptx", "xlsx", "ods", "odp",
];

const PROFILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry">
<item oor:path="/org.openoffice.Office.Common/Security/Scripting">
<prop oor:name="DisableMacrosExecution" oor:op="fuse"><value>true</value></prop>
<prop oor:name="DisableActiveContent" oor:op="fuse"><value>true</value></prop>
<prop oor:name="BlockUntrustedRefererLinks" oor:op="fuse"><value>true</value></prop>
</item></oor:items>"#;

fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}

fn clean_fragment(html: &str, export: bool) -> String {
    let tags = "p h1 h2 h3 h4 h5 h6 div strong b i em u s sub sup pre code br hr blockquote ol ul li table thead tbody tr th td";
    let mut builder = ammonia::Builder::default();
    builder
        .tags(tags.split_ascii_whitespace().collect())
        .generic_attributes(HashSet::new())
        .tag_attributes(HashMap::new())
        .clean_content_tags(
            [
                "head", "title", "script", "style", "object", "svg", "iframe",
            ]
            .into(),
        )
        .link_rel(None);
    if export {
        builder
            .add_tags(["span"])
            .add_generic_attributes(["style"])
            .add_tag_attributes("td", ["colspan", "rowspan"])
            .add_tag_attributes("th", ["colspan", "rowspan"])
            .attribute_filter(crate::writer_styles::filter);
    }
    builder.clean(html).to_string()
}

fn writer_html(html: &str) -> String {
    let safe =
        clean_fragment(html, true).replace("<table>", r#"<table border="1" cellpadding="4">"#);
    format!(r#"<!doctype html><html><head><meta charset="utf-8"></head><body>{safe}</body></html>"#)
}

// Each conversion uses a separate profile to avoid forwarding jobs to a user's open session.
fn convert(dir: &Path, file: &Path, format: &str) -> io::Result<PathBuf> {
    let profile = dir.join("profile");
    fs::create_dir_all(profile.join("user"))?;
    fs::write(profile.join("user/registrymodifications.xcu"), PROFILE)?;
    let uri =
        Url::from_directory_path(&profile).map_err(|_| io::Error::other("Profil non valide."))?;
    let output = dir.join("result").with_extension(format);
    let url = |p: &Path| {
        Url::from_file_path(p).map_err(|_| io::Error::other("Chemin de document invalide."))
    };
    let mut child = crate::writer::command()?
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("TMPDIR", dir)
        .env("LANG", "fr_FR.UTF-8")
        .env("SAL_USE_VCLPLUGIN", "svp")
        .env("SAL_DISABLE_PRINTERLIST", "1")
        .arg(uri.as_str())
        .arg(url(file)?.as_str())
        .arg(url(&output)?.as_str())
        .arg(format)
        .spawn()
        .map_err(|_| io::Error::other("Impossible de lancer le moteur Writer intégré."))?;
    match child.wait_timeout(Duration::from_secs(60)) {
        Ok(Some(status)) if status.success() => (),
        Ok(Some(_)) => return Err(io::Error::other("Échec de la conversion LibreOffice.")),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("LibreOffice interrompu (limite de 60 s)."));
        }
    }
    let expected: &[u8] = match format {
        "pdf" => b"%PDF-",
        "html" => b"<!DOCTYPE html",
        "fodt" => b"<?xml",
        _ => b"PK\x03\x04",
    };
    let mut bytes = vec![0; expected.len()];
    if !output.symlink_metadata().is_ok_and(|s| s.is_file())
        || File::open(&output)?.read_exact(&mut bytes).is_err()
        || bytes != expected
    {
        return Err(io::Error::other(
            "LibreOffice n’a pas produit le document attendu.",
        ));
    }
    Ok(output)
}

pub fn editable_html(file: &Path) -> Result<String, String> {
    let dir = TempDir::new().map_err(|_| "Dossier temporaire indisponible.")?;
    let output = convert(dir.path(), file, "html").map_err(|e| e.to_string())?;
    if output.metadata().map_err(|_| "Copie indisponible.")?.len() > 32_000_000 {
        return Err("Copie trop volumineuse pour l’éditeur.".into());
    }
    let raw = fs::read_to_string(output).map_err(|_| "Le texte du document est illisible.")?;
    let html = clean_fragment(&raw, false);
    if html.encode_utf16().count() > 8_000_000 {
        return Err("Copie trop volumineuse pour l’éditeur.".into());
    }
    let text = html2text::config::plain_no_decorate()
        .string_from_read(html.as_bytes(), 8192)
        .map_err(|_| "Texte illisible.")?;
    if text.trim().is_empty() {
        return Err("Writer n’a trouvé aucun texte modifiable.".into());
    }
    Ok(html)
}

pub fn check_writer() -> Result<(), String> {
    let work = TempDir::new().map_err(|_| "Dossier temporaire indisponible.")?;
    for format in ["docx", "odt", "pdf"] {
        let path = work.path().join(format!("Contrôle Writer.{format}"));
        export_office("<h1>StudyDesk</h1><p>Contrôle de la conversion.</p>", &path)?;
        if format != "pdf" {
            let item = import_file(&path, &work.path().join("assets"))?;
            if !item["meta"]["pdf"].is_string() || !editable_html(&path)?.contains("StudyDesk") {
                return Err("Échec du contrôle de réouverture Writer.".into());
            }
        }
    }
    Ok(())
}

pub fn export_office(html: &str, dest: &Path) -> Result<(), String> {
    export_document(&json!({"officeHtml":html}), dest)
}

pub fn preview(args: &Value) -> Result<Value, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let temp = TempDir::new().map_err(|_| "Dossier temporaire indisponible.")?;
    let pdf = temp.path().join("aperçu.pdf");
    export_document(args, &pdf)?;
    if pdf.metadata().map_err(|_| "Aperçu indisponible.")?.len() > 16_000_000 {
        return Err("Aperçu trop volumineux. Exportez le PDF pour l’ouvrir.".into());
    }
    let bytes = fs::read(pdf).map_err(|_| "Aperçu illisible.")?;
    Ok(Value::String(STANDARD.encode(bytes)))
}

pub fn export_document(args: &Value, dest: &Path) -> Result<(), String> {
    let html = args["officeHtml"].as_str().ok_or("Document invalide.")?;
    let layout = if args["layout"].is_null() {
        crate::layout::Layout::default()
    } else {
        serde_json::from_value(args["layout"].clone()).map_err(|_| "Mise en page invalide.")?
    };
    fn export(html: &str, dest: &Path, layout: &crate::layout::Layout) -> io::Result<()> {
        let format = extension(dest);
        if !dest.is_absolute() || !matches!(format.as_str(), "docx" | "odt" | "pdf") {
            return Err(io::Error::other(
                "Choisissez une extension PDF, DOCX ou ODT.",
            ));
        }
        if html.len() > 32_000_000 {
            return Err(io::Error::other("Export trop volumineux."));
        }
        let dir = TempDir::new()?;
        let file = dir.path().join("document.html");
        fs::write(&file, writer_html(html))?;
        let flat = convert(dir.path(), &file, "fodt")?;
        if flat.metadata()?.len() > 96_000_000 {
            return Err(io::Error::other("Document Writer trop volumineux."));
        }
        let styled = layout.render(&fs::read_to_string(&flat)?)?;
        fs::write(&flat, styled)?;
        let output = convert(dir.path(), &flat, &format)?;
        let mut stage = NamedTempFile::new_in(
            dest.parent()
                .ok_or_else(|| io::Error::other("Dossier inconnu."))?,
        )?;
        io::copy(&mut File::open(output)?, stage.as_file_mut())?;
        stage.as_file().sync_all()?;
        stage.persist(dest)?;
        Ok(())
    }
    export(html, dest, &layout).map_err(|e| e.to_string())
}

// Stream manuals in chunks; publish the complete file under the hash without clobbering.
fn archive(source: &Path, assets: &Path) -> io::Result<(String, String, u64)> {
    let mut file = File::open(source)?;
    let mut stage = NamedTempFile::new_in(assets)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 128 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        stage.write_all(&buffer[..n])?;
    }
    stage.as_file().sync_all()?;
    let size = stage.as_file().metadata()?.len();
    let sha256 = format!("{:x}", hash.finalize());
    let asset = format!("{sha256}.{}", extension(source));
    let dest = assets.join(&asset);
    if let Err(e) = stage.persist_noclobber(&dest) {
        if e.error.kind() != io::ErrorKind::AlreadyExists || !dest.symlink_metadata()?.is_file() {
            return Err(e.error);
        }
        let mut previous = Sha256::new();
        io::copy(&mut File::open(dest)?, &mut previous)?;
        if format!("{:x}", previous.finalize()) != sha256 {
            return Err(io::Error::other("Ressource locale altérée."));
        }
    }
    Ok((asset, sha256, size))
}

fn import(source: &Path, assets: &Path) -> io::Result<Value> {
    let ext = extension(source);
    if !source.is_absolute()
        || !EXTENSIONS.contains(&ext.as_str())
        || !source.symlink_metadata()?.is_file()
    {
        return Err(io::Error::other(
            "Sélectionnez un fichier local pris en charge.",
        ));
    }
    fs::create_dir_all(assets)?;
    let filename = source.file_name().unwrap_or_default().to_string_lossy();
    let title = source.file_stem().unwrap_or_default().to_string_lossy();
    let (asset, sha256, size) = archive(source, assets)?;
    let file = assets.join(&asset);
    let mut meta = json!({"filename":filename,"asset":asset,"sha256":sha256,"size":size});
    let mut content = String::new();
    match ext.as_str() {
        "pdf" => meta["pdf"] = json!(asset),
        "txt" | "md" | "markdown" | "csv" => {
            const LIMIT: u64 = 1024 * 1024;
            let mut prefix = Vec::new();
            File::open(file)?.take(LIMIT).read_to_end(&mut prefix)?;
            let text = String::from_utf8_lossy(&prefix).replace('\0', "�");
            content = format!("<pre>{}</pre>", ammonia::clean_text(&text));
            if size > LIMIT {
                meta["warning"] = json!("Aperçu limité au premier Mio du fichier UTF-8.");
            }
        }
        "png" | "jpeg" | "jpg" => (),
        "svg" | "heic" => {
            meta["warning"] = json!("Original conservé. Aperçu indisponible pour ce format.")
        }
        _ => {
            let result = TempDir::new().and_then(|dir| {
                let output = convert(dir.path(), &file, "pdf")?;
                archive(&output, assets)
            });
            match result {
                Ok((pdf, _, _)) => meta["pdf"] = json!(pdf),
                Err(e) => {
                    meta["warning"] = json!(format!("Original conservé. Aperçu indisponible. {e}"))
                }
            }
        }
    }
    let title = if title.trim().is_empty() {
        filename
    } else {
        title
    };
    Ok(json!({"title":title,"content":content,"meta":meta}))
}

pub fn import_file(source: &Path, assets: &Path) -> Result<Value, String> {
    import(source, assets).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_import_is_safe_deduplicated_and_checked() {
        let dir = TempDir::new().unwrap();
        let assets = dir.path().join("assets");
        let file = dir.path().join("Leçon.TXT");
        fs::write(&file, "café <script>1</script>\0").unwrap();
        let first = import_file(&file, &assets).unwrap();
        assert_eq!(first["title"], "Leçon");
        assert!(!first["content"].as_str().unwrap().contains("<script>"));
        assert!(!first["content"].as_str().unwrap().contains('\0'));
        assert_eq!(first, import_file(&file, &assets).unwrap());
        assert_eq!(fs::read_dir(&assets).unwrap().count(), 1);
        let saved = assets.join(first["meta"]["asset"].as_str().unwrap());
        assert_eq!(fs::read(&file).unwrap(), fs::read(&saved).unwrap());
        fs::write(saved, "altéré").unwrap();
        assert!(import_file(&file, &assets).is_err());
    }

    #[test]
    fn reject_unsupported_sources_and_targets() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("script.sh");
        fs::write(&file, "original").unwrap();
        assert!(import_file(&file, dir.path()).is_err());
        assert!(export_office("<p>Test</p>", &file).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "original");
    }

    #[test]
    fn writer_receives_no_external_resources() {
        let html = writer_html(
            r#"<style>@import 'evil';</style><script>evil()</script>
            <img src="file:///secret"><p style="background:url(https://evil)"><b>Résumé</b></p>
            <a href="https://evil">Texte</a>"#,
        );
        assert!(html.contains("<b>Résumé</b>"));
        assert!(!html.contains("evil"));
        assert!(!html.contains("secret"));
    }

    #[test]
    #[ignore = "Nécessite LibreOffice Writer et pdftotext"]
    fn libreoffice_round_trip() {
        let dir = TempDir::new().unwrap();
        let assets = dir.path().join("assets");
        for extension in ["pdf", "docx", "odt"] {
            let path = dir.path().join(format!("Leçon numéro 1.{extension}"));
            export_office(
                "<h1>Équations</h1><p>Bonjour <strong>StudyDesk</strong>.</p><p>(1) / (2) + √(9) + x<sup>2</sup></p>",
                &path,
            )
            .unwrap();
            let imported = import_file(&path, &assets).unwrap();
            let meta = &imported["meta"];
            assert!(meta["warning"].is_null(), "{meta}");
            let saved = assets.join(meta["asset"].as_str().unwrap());
            assert_eq!(fs::read(&path).unwrap(), fs::read(saved).unwrap());
            let pdf = assets.join(meta["pdf"].as_str().unwrap());
            let out = std::process::Command::new("pdftotext")
                .arg(pdf)
                .arg("-")
                .output()
                .unwrap();
            assert!(out.status.success());
            let text = String::from_utf8(out.stdout).unwrap();
            assert!(
                text.contains("Équations")
                    && text.contains("Bonjour StudyDesk.")
                    && text.contains("(1) / (2) + √(9) + x")
                    && !text.contains('\\'),
                "{text}"
            );
        }
    }
    #[test]
    #[ignore = "Nécessite LibreOfficeKit et Poppler"]
    fn libreoffice_pages() {
        let temp = TempDir::new().unwrap();
        let args = json!({"officeHtml":"<p>Document de test</p>".repeat(85),
                "layout":{"header":"Étude & cours","footer":"Révision","numbers":true,"landscape":true,"columns":2,"margin":25}});
        for ext in ["pdf", "odt", "docx"] {
            let path = temp.path().join(format!("document.{ext}"));
            export_document(&args, &path).unwrap();
            let work = TempDir::new().unwrap();
            let pdf = if ext == "pdf" {
                path
            } else {
                convert(work.path(), &path, "pdf").unwrap()
            };
            let info = std::process::Command::new("pdfinfo")
                .arg(&pdf)
                .env("LC_ALL", "C")
                .output()
                .unwrap();
            let info = String::from_utf8(info.stdout).unwrap();
            let size = info
                .lines()
                .find(|line| line.starts_with("Page size:"))
                .unwrap();
            assert!(
                size.contains("A4")
                    && size
                        .split_whitespace()
                        .nth(2)
                        .unwrap()
                        .parse::<f32>()
                        .unwrap()
                        > 840.0,
                "{size}"
            );
            let output = std::process::Command::new("pdftotext")
                .arg("-layout")
                .arg(pdf)
                .arg("-")
                .output()
                .unwrap();
            let text = String::from_utf8(output.stdout).unwrap();
            let pages: Vec<_> = text
                .split('\u{c}')
                .filter(|p| !p.trim().is_empty())
                .collect();
            assert!(pages.len() > 1);
            assert!(
                pages[0]
                    .lines()
                    .any(|line| line.matches("Document de test").count() == 2),
                "{ext} {}",
                pages[0]
            );
            for (i, page) in pages.iter().enumerate() {
                let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(
                    page.contains("Étude & cours")
                        && page.contains("Révision")
                        && page.contains(&format!("{} / {}", i + 1, pages.len())),
                    "{ext} {page}"
                );
            }
        }
    }

    #[test]
    fn writer_reconstructs_only_supported_styles() {
        let input = r##"<p style="text-align:center;line-height:1.5;background:url(file:///test)">
            <span style="font-family:'Times New Roman';color:rgb(35, 95, 173);font-size:24pt;background-color:#fee856">Exemple</span>
            <span style="font-family:attr(test);color:var(--test);background-color:url(test);font-size:255pt">Suite</span>
            </p><table><tr><td colspan="3" rowspan="9999">Cellule</td></tr></table>"##;
        let html = writer_html(input);
        assert!(html.contains("text-align:center;line-height:150%;"));
        assert!(html.contains(
            "font-family:Times New Roman;color:#235fad;font-size:24pt;background-color:#fee856;"
        ));
        assert!(html.contains("colspan=\"3\"") && !html.contains("rowspan"));
        assert!(!html.contains("test") && !html.contains("255pt"));
        assert!(!clean_fragment(input, false).contains("style="));
    }

    #[test]
    #[ignore = "Nécessite LibreOfficeKit et pdftohtml"]
    fn libreoffice_styles() {
        let temp = TempDir::new().unwrap();
        for ext in ["pdf", "docx", "odt"] {
            let path = temp.path().join(format!("document.{ext}"));
            export_office(r#"<p style="text-align:center"><span style="font-family:Arial;font-size:24pt;color:rgb(35, 95, 173)">Exemple</span></p>"#,&path).unwrap();
            let work = TempDir::new().unwrap();
            let pdf = if ext == "pdf" {
                path
            } else {
                convert(work.path(), &path, "pdf").unwrap()
            };
            let output = std::process::Command::new("pdftohtml")
                .args(["-xml", "-stdout", "-zoom", "1"])
                .arg(pdf)
                .output()
                .unwrap();
            let xml = String::from_utf8(output.stdout).unwrap();
            assert!(
                xml.contains("Exemple") && xml.contains("#235fad") && xml.contains("size=\"24\""),
                "{ext} {xml}"
            );
            let left = xml
                .split("left=\"")
                .nth(2)
                .unwrap()
                .split('"')
                .next()
                .unwrap()
                .parse::<u32>()
                .unwrap();
            assert!((220..=280).contains(&left), "{ext} {xml}");
        }
    }
}
