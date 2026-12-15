use chrono::{NaiveDate, SecondsFormat, Utc};
use rusqlite::{Connection, OpenFlags, Params, Row, Transaction, TransactionBehavior, params};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::fs::OpenOptions;
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

type Result<T> = std::result::Result<T, String>;
const APP_ID: i64 = 0x53444149;
const META: &str = "id, kind, parentId, title, color, icon, year, due, done, meta,
    version, createdAt, updatedAt, trashGroup IS NOT NULL AS deleted";

pub struct Store(pub(crate) Connection);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    title: String,
    kind: String,
    parent_id: Option<String>,
    #[serde(default)]
    content: String,
    #[serde(default)]
    year: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    due: String,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    meta: Map<String, Value>,
}

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn bounded(value: &str, max: usize) -> bool {
    !value.contains('\0') && value.encode_utf16().count() <= max
}

fn id_of(args: &Value) -> Result<&str> {
    args["id"]
        .as_str()
        .filter(|s| Uuid::parse_str(s).is_ok())
        .ok_or_else(|| "Identifiant invalide.".into())
}

fn row_json(row: &Row) -> rusqlite::Result<Value> {
    let mut object = Map::new();
    for (i, name) in row.as_ref().column_names().into_iter().enumerate() {
        let value = match name {
            "deleted" | "done" => Value::Bool(row.get(i)?),
            "version" => Value::from(row.get::<_, i64>(i)?),
            "meta" => serde_json::from_str::<Map<String, Value>>(&row.get::<_, String>(i)?)
                .map(Value::Object)
                .map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        i,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?,
            _ => Value::from(row.get::<_, Option<String>>(i)?),
        };
        object.insert(name.into(), value);
    }
    Ok(Value::Object(object))
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path).map_err(error)?, false)
    }

    pub fn open_read_only(path: &Path) -> Result<Self> {
        Self::init(
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(error)?,
            true,
        )
    }

    fn init(db: Connection, readonly: bool) -> Result<Self> {
        db.busy_timeout(Duration::from_secs(3)).map_err(error)?;
        db.execute_batch("PRAGMA trusted_schema = OFF; PRAGMA foreign_keys = ON;")
            .map_err(error)?;
        let scalar = |sql| {
            db.query_row(sql, [], |row| row.get::<_, i64>(0))
                .map_err(error)
        };
        let version = match (
            scalar("PRAGMA application_id")?,
            scalar("PRAGMA user_version")?,
        ) {
            // A read-only v1 file is an older backup being checked before restore.
            (APP_ID, v @ (1 | 2)) => v,
            (0, 0) if !readonly && scalar("SELECT COUNT(*) FROM sqlite_schema")? == 0 => 0,
            _ => return Err("Bibliothèque StudyDesk inconnue ou version incompatible.".into()),
        };
        if !readonly && version < 2 {
            // One transaction per database: a failed migration leaves v1 intact.
            let tx = db.unchecked_transaction().map_err(error)?;
            if version == 0 {
                tx.execute_batch(include_str!("schema.sql")).map_err(error)?;
            }
            tx.execute_batch(include_str!("profile_v2.sql"))
                .map_err(error)?;
            tx.commit().map_err(error)?;
        }
        if !readonly {
            // secure_delete overwrites freed pages, so forgotten profile text leaves the file.
            db.execute_batch(
                "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA secure_delete = ON;",
            )
            .map_err(error)?;
        }
        Ok(Self(db))
    }

    fn one(&self, sql: &str, args: impl Params) -> Result<Value> {
        self.0
            .query_row(sql, args, row_json)
            .map_err(|err| match err {
                rusqlite::Error::QueryReturnedNoRows => "Document ou version introuvable.".into(),
                other => error(other),
            })
    }

    fn many(&self, sql: &str, args: impl Params) -> Result<Value> {
        let mut stmt = self.0.prepare(sql).map_err(error)?;
        let rows = stmt.query_map(args, row_json).map_err(error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map(Value::Array)
            .map_err(error)
    }

    fn read(&self, id: &str) -> Result<Value> {
        self.one(
            &format!("SELECT {META}, content FROM items WHERE id=?"),
            [id],
        )
    }

    pub fn call(&self, op: &str, args: Value) -> Result<Value> {
        match op {
            "list" => self.many(
                &format!("SELECT {META} FROM items ORDER BY updatedAt DESC, seq DESC"),
                [],
            ),
            "read" => self.read(id_of(&args)?),
            "history" => self.many(
                &format!("SELECT {META} FROM snapshots WHERE id=? ORDER BY version DESC"),
                [id_of(&args)?],
            ),
            "version" => self.one(
                &format!("SELECT {META}, content FROM snapshots WHERE id=? AND version=?"),
                params![
                    id_of(&args)?,
                    args["version"].as_i64().ok_or("Version invalide.")?
                ],
            ),
            "search" => self.search(args["query"].as_str().ok_or("Recherche invalide.")?),
            "save" | "trash" | "restore" => {
                // Acquire a write lock *before* checking the revision; dropping rolls back any error.
                let tx = Transaction::new_unchecked(&self.0, TransactionBehavior::Immediate)
                    .map_err(error)?;
                let action = self.mutate(op, args)?;
                tx.commit().map_err(error)?;
                Ok(action)
            }
            _ => Err("Opération inconnue.".into()),
        }
    }

    fn search(&self, query: &str) -> Result<Value> {
        if !bounded(query, 512) {
            return Err("Recherche limitée à 512 caractères.".into());
        }
        // Split punctuation and quote every prefix. Never interpret FTS syntax from the user.
        let terms = query
            .split(|c: char| !c.is_alphanumeric() && !('\u{300}'..='\u{36f}').contains(&c))
            .filter(|s| !s.is_empty())
            .map(|s| format!("\"{s}\"*"))
            .collect::<Vec<_>>();
        if terms.is_empty() {
            return Ok(json!([]));
        }
        self.many(
            &format!(
                "SELECT {META} FROM items
            JOIN (SELECT rowid, bm25(idx,8,1) AS score FROM idx WHERE idx MATCH ?) AS hits
            ON hits.rowid=items.seq WHERE trashGroup IS NULL
            ORDER BY hits.score, updatedAt DESC LIMIT 100"
            ),
            [terms.join(" AND ")],
        )
    }

    fn validate_parent(&self, id: &str, kind: &str, parent: Option<&str>) -> Result<()> {
        let Some(parent) = parent else { return Ok(()) };
        if kind == "subject" {
            return Err("Un cahier doit rester à la racine.".into());
        }
        let parent_kind: String = self
            .0
            .query_row(
                "SELECT kind FROM items WHERE id=? AND trashGroup IS NULL",
                [parent],
                |r| r.get(0),
            )
            .map_err(|_| "Parent absent ou dans la corbeille.")?;
        if kind == "chapter" && parent_kind != "subject" {
            return Err("Choisissez un cahier pour le chapitre.".into());
        }
        let cycle: bool = self
            .0
            .query_row(
                "
            WITH RECURSIVE ancestors(id) AS (
                SELECT ? UNION SELECT parentId FROM items JOIN ancestors ON items.id=ancestors.id
            ) SELECT EXISTS(SELECT 1 FROM ancestors WHERE id=?)",
                [parent, id],
                |r| r.get(0),
            )
            .map_err(error)?;
        if cycle {
            return Err("Ce déplacement créerait une boucle.".into());
        }
        Ok(())
    }

    fn mutate(&self, op: &str, args: Value) -> Result<Value> {
        let previous = if op == "save" && args.get("id").is_none() {
            json!({})
        } else {
            let item = self.read(id_of(&args)?)?;
            if args["version"] != item["version"] {
                return Err(
                    "Conflit de version. Rechargez le document avant de le modifier.".into(),
                );
            }
            item
        };
        let id = previous["id"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        match op {
            "save" => self.save(&id, previous, args)?,
            "trash" => {
                if previous["deleted"] == true {
                    return Err("Élément déjà dans la corbeille.".into());
                }
                // Restore only descendants trashed now. Keep older deletions independent.
                self.0.execute("
                    WITH RECURSIVE tree(id) AS (
                        SELECT ?1 UNION SELECT i.id FROM items i JOIN tree t ON t.id=i.parentId
                        WHERE i.trashGroup IS NULL
                    )
                    UPDATE items SET trashGroup=?1, version=version+1, updatedAt=?2 WHERE id IN tree",
                    params![id, now()]).map_err(error)?;
            }
            "restore" => {
                if previous["deleted"] != true {
                    return Err("Élément déjà actif.".into());
                }
                self.validate_parent(
                    &id,
                    previous["kind"].as_str().unwrap_or_default(),
                    previous["parentId"].as_str(),
                )?;
                self.0
                    .execute(
                        "UPDATE items SET trashGroup=NULL, version=version+1, updatedAt=?
                    WHERE trashGroup=?",
                        params![now(), id],
                    )
                    .map_err(error)?;
            }
            _ => return Err("Opération inconnue.".into()),
        }
        self.read(&id)
    }

    fn save(&self, id: &str, mut item: Value, patch: Value) -> Result<()> {
        if item["deleted"] == true {
            return Err("Restaurez le document avant de le modifier.".into());
        }
        if item.get("kind").is_some()
            && patch.get("kind").is_some()
            && patch["kind"] != item["kind"]
        {
            return Err("Le type du document est immuable.".into());
        }
        let reindex = item.get("id").is_none()
            || ["title", "content"]
                .iter()
                .any(|k| patch.get(*k).is_some() && patch[*k] != item[*k]);
        let Value::Object(changes) = patch else {
            return Err("Arguments invalides.".into());
        };
        item.as_object_mut()
            .ok_or("Document invalide.")?
            .extend(changes);
        let doc: Document =
            serde_json::from_value(item).map_err(|_| "Champs du document invalides.")?;
        let title = doc.title.trim();
        let meta = Value::Object(doc.meta).to_string();
        if !matches!(
            doc.kind.as_str(),
            "subject"
                | "chapter"
                | "lesson"
                | "note"
                | "exercise"
                | "resource"
                | "exam"
                | "card"
                | "graph"
        ) {
            return Err("Type de document inconnu.".into());
        }
        if title.is_empty() || !bounded(title, 512) {
            return Err("Saisissez un titre de 1 à 512 caractères.".into());
        }
        if !doc.due.is_empty()
            && (doc.due.len() != 10
                || !NaiveDate::parse_from_str(&doc.due, "%Y-%m-%d")
                    .is_ok_and(|date| date.to_string() == doc.due))
        {
            return Err("Date invalide.".into());
        }
        if !bounded(&doc.year, 64)
            || !bounded(&doc.icon, 128)
            || !bounded(&doc.color, 64)
            || !bounded(&doc.content, 8_000_000)
            || !bounded(&meta, 1_000_000)
        {
            return Err("Contenu invalide ou trop volumineux.".into());
        }
        self.validate_parent(id, &doc.kind, doc.parent_id.as_deref())?;
        let seq: i64 = self.0.query_row("
            INSERT INTO items(id,kind,parentId,title,color,icon,year,due,done,meta,content,version,createdAt,updatedAt)
            VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,1,?12,?12)
            ON CONFLICT(id) DO UPDATE SET parentId=excluded.parentId, title=excluded.title,
                color=excluded.color, icon=excluded.icon, year=excluded.year, due=excluded.due,
                done=excluded.done, meta=excluded.meta, content=excluded.content,
                updatedAt=excluded.updatedAt, version=items.version+1 RETURNING seq",
            params![id,doc.kind,doc.parent_id,title,doc.color,doc.icon,doc.year,doc.due,doc.done,meta,doc.content,now()],
            |r|r.get(0)).map_err(error)?;
        if reindex {
            let body = html2text::config::plain_no_decorate()
                .link_footnotes(false)
                .string_from_read(doc.content.as_bytes(), 8192)
                .map_err(error)?;
            self.0
                .execute(
                    "INSERT OR REPLACE INTO idx(rowid, title, body) VALUES(?, ?, ?)",
                    params![seq, title, body],
                )
                .map_err(error)?;
        }
        Ok(())
    }

    pub fn snapshot(&self, dest: &Path) -> Result<()> {
        if self.0.is_readonly("main").map_err(error)? {
            return Err("Bibliothèque en lecture seule.".into());
        }
        let name = dest.to_str().ok_or("Chemin de sauvegarde invalide.")?;
        let mut options = OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(dest).map_err(error)?;
        if let Err(e) = self.0.execute("VACUUM INTO ?", [name]) {
            let _ = std::fs::remove_file(dest);
            return Err(error(e));
        }
        Ok(())
    }

    pub fn check(&self) -> Result<()> {
        let status: String = self
            .0
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .map_err(error)?;
        if status != "ok"
            || self
                .0
                .prepare("PRAGMA foreign_key_check")
                .map_err(error)?
                .exists([])
                .map_err(error)?
        {
            return Err("Bibliothèque endommagée.".into());
        }
        self.many(
            &format!("SELECT {META}, content FROM snapshots LIMIT 1"),
            [],
        )?;
        self.0
            .prepare("SELECT rowid FROM idx LIMIT 1")
            .map_err(error)?
            .exists([])
            .map_err(error)?;
        let version: i64 = self
            .0
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(error)?;
        if version >= 2 {
            for table in ["profile_entries", "profile_history", "profile_forgotten", "profile_settings"] {
                self.0
                    .prepare(&format!("SELECT 1 FROM {table} LIMIT 1"))
                    .map_err(error)?
                    .exists([])
                    .map_err(error)?;
            }
        }
        Ok(())
    }

    pub fn assets(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .0
            .prepare(
                "
            SELECT meta->>'$.asset' FROM snapshots WHERE meta->>'$.asset' IS NOT NULL
            UNION SELECT meta->>'$.pdf' FROM snapshots WHERE meta->>'$.pdf' IS NOT NULL
        ",
            )
            .map_err(error)?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(error)?;
        rows.collect::<rusqlite::Result<_>>().map_err(error)
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
