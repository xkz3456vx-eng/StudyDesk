use crate::store::Store;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use uuid::Uuid;
type Result<T> = std::result::Result<T, String>;
pub struct Library {
    pub store: Store,
    pub root: PathBuf,
    pub dir: PathBuf,
    /// Who acts through this handle: "user" in the app, "claude" or "codex" for MCP.
    pub author: String,
}
fn err(e: impl ToString) -> String {
    e.to_string()
}
pub(crate) fn digest(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(path).map_err(err)?, &mut hash).map_err(err)?;
    Ok(format!("{:x}", hash.finalize()))
}
pub(crate) fn valid_asset(name: &str) -> bool {
    name.split_once('.').is_some_and(|(key, ext)| {
        key.len() == 64
            && key.bytes().all(|c| c.is_ascii_hexdigit())
            && (1..=8).contains(&ext.len())
            && ext.bytes().all(|c| c.is_ascii_alphanumeric())
    })
}
fn copy(from: &Path, to: &Path) -> Result<String> {
    if !from.symlink_metadata().map_err(err)?.is_file() {
        return Err("Source invalide".into());
    }
    fs::copy(from, to).map_err(err)?;
    digest(to)
}
impl Library {
    pub fn open(root: &Path) -> Result<Self> {
        let dir = match fs::read_to_string(root.join("current")) {
            Ok(s) => {
                let p = root.join(Uuid::parse_str(&s).map_err(err)?.to_string());
                if !p.join("library.sqlite").is_file() {
                    return Err("Bibliothèque manquante".into());
                }
                p
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => root.join("library"),
            Err(e) => return Err(err(e)),
        };
        fs::create_dir_all(dir.join("assets")).map_err(err)?;
        let lib = Self {
            store: Store::open(&dir.join("library.sqlite"))?,
            root: root.to_owned(),
            dir,
            author: "user".into(),
        };
        lib.write_profile()?;
        Ok(lib)
    }
    /// STUDENT_PROFILE.md is a render of the database, replaced atomically.
    pub fn write_profile(&self) -> Result<()> {
        // Unique name: the app and MCP engines may render at the same time.
        let tmp = self.dir.join(format!(".STUDENT_PROFILE.{}.tmp", Uuid::new_v4()));
        fs::write(&tmp, self.store.profile_markdown()?).map_err(err)?;
        fs::rename(tmp, self.dir.join("STUDENT_PROFILE.md")).map_err(err)
    }
    pub fn backup(&self, parent: &Path) -> Result<Value> {
        let temp = tempfile::Builder::new()
            .prefix("StudyDesk-")
            .tempdir_in(parent)
            .map_err(err)?;
        let dir = temp.path();
        let db = dir.join("library.sqlite");
        self.store.snapshot(&db)?;
        fs::create_dir(dir.join("assets")).map_err(err)?;
        let snapshot = Store::open_read_only(&db)?;
        snapshot.check()?;
        let mut files = BTreeMap::new();
        for name in snapshot.assets()? {
            if !valid_asset(&name) {
                return Err("Ressource invalide".into());
            }
            let file = Path::new("assets").join(&name);
            files.insert(name, copy(&self.dir.join(&file), &dir.join(&file))?);
        }
        drop(snapshot);
        let manifest = json!({"format":1,"db":digest(&db)?,"files":files});
        fs::write(dir.join("manifest.json"), manifest.to_string()).map_err(err)?;
        Ok(json!(temp.keep()))
    }
    pub fn recover(&mut self, src: &Path) -> Result<Value> {
        let manifest: Value =
            serde_json::from_slice(&fs::read(src.join("manifest.json")).map_err(err)?)
                .map_err(err)?;
        let stage = tempfile::tempdir_in(&self.root).map_err(err)?;
        let db = stage.path().join("library.sqlite");
        if manifest["format"] != 1 || copy(&src.join("library.sqlite"), &db)? != manifest["db"] {
            return Err("Sauvegarde altérée".into());
        }
        let check = Store::open_read_only(&db)?;
        check.check()?;
        fs::create_dir(stage.path().join("assets")).map_err(err)?;
        for name in check.assets()? {
            if !valid_asset(&name) {
                return Err("Nom de fichier invalide".into());
            }
            let asset = Path::new("assets").join(&name);
            if copy(&src.join(&asset), &stage.path().join(&asset))? != manifest["files"][&name] {
                return Err("Fichier altéré".into());
            }
        }
        drop(check);
        let key = Uuid::new_v4().to_string();
        let next = self.root.join(&key);
        fs::rename(stage.path(), &next).map_err(err)?;
        let store = Store::open(&next.join("library.sqlite"))?;
        let switch = self.root.join(format!("current-{key}"));
        fs::write(&switch, key).map_err(err)?;
        fs::rename(switch, self.root.join("current")).map_err(err)?;
        self.store = store;
        self.dir = next;
        self.write_profile()?;
        Ok(json!(true))
    }
    pub fn call(&self, op: &str, a: Value) -> Result<Value> {
        if let Some(op) = op.strip_prefix("ai.") {
            // Keys and sign-ins belong to the student, never to an agent session.
            if self.author != "user" {
                return Err("Connexions IA réservées à l’élève dans StudyDesk.".into());
            }
            return match op {
                "preview" => crate::tutor::preview(self, &a),
                "send" => crate::tutor::Request::prepare(self, &a)?.send(),
                _ => crate::connect::call(&self.root, op, a),
            };
        }
        if let Some(op) = op.strip_prefix("school.") {
            // Comptes scolaires et données personnelles : jamais pour un agent.
            if self.author != "user" {
                return Err("Vie scolaire réservée à l’élève dans StudyDesk.".into());
            }
            return crate::school::call(&self.root, op, a);
        }
        if let Some(op) = op.strip_prefix("profile.") {
            if op == "file" {
                return Ok(json!(self.dir.join("STUDENT_PROFILE.md")));
            }
            let result = self.store.profile(op, a, &self.author)?;
            if !crate::profile::READS.contains(&op) {
                // The write is committed; a failed render must not report it as lost.
                // The file is rendered again at the next write and at every opening.
                let _ = self.write_profile();
            }
            return Ok(result);
        }
        match op {
            "ocrPage" => crate::ocr::recognize(&self.author,&a),
            "officePreview" if self.author == "user" => crate::office::preview(&a),
            "asset" => {
                let name = a["name"].as_str().ok_or("Fichier absent")?;
                if !valid_asset(name)
                    || !matches!(
                        name.split_once('.').unwrap().1,
                        "pdf" | "jpg" | "jpeg" | "png"
                    )
                {
                    return Err("Format non autorisé".into());
                }
                Ok(json!(self.dir.join("assets").join(name)))
            }
            "access" => {
                let item = self.store.call("read", a)?;
                Ok(json!([
                    "--db",
                    self.dir.join("library.sqlite"),
                    "--allow",
                    item["id"]
                ]))
            }
            _ => self.store.call(op, a),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery() {
        let root = tempfile::tempdir().unwrap();
        let mut lib = Library::open(root.path()).unwrap();
        let file = format!("{}.pdf", "a".repeat(64));
        fs::write(lib.dir.join("assets").join(&file), b"pdf").unwrap();
        let item = lib
            .call(
                "save",
                json!({"kind":"resource","title":"Manuel","meta":{"asset":file}}),
            )
            .unwrap();
        // The student profile travels with the full backup.
        lib.call("profile.add", json!({"section":"goals","text":"Objectif sauvegardé"}))
            .unwrap();
        let backup = lib.backup(root.path()).unwrap();
        let path = Path::new(backup.as_str().unwrap());
        lib.call("trash", item.clone()).unwrap();
        lib.recover(path).unwrap();
        drop(lib);
        let mut lib = Library::open(root.path()).unwrap();
        assert_eq!(lib.call("read", item.clone()).unwrap(), item);
        let profile = lib.call("profile.list", json!({})).unwrap();
        assert_eq!(profile["entries"][0]["text"], "Objectif sauvegardé");
        assert!(fs::read_to_string(lib.dir.join("STUDENT_PROFILE.md")).unwrap().contains("Objectif sauvegardé"));
        fs::write(path.join("assets").join(&file), b"oops").unwrap();
        assert!(lib.recover(path).is_err());
        assert_eq!(lib.call("read", item.clone()).unwrap(), item);
    }
}
