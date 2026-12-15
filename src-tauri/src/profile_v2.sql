-- Migration v1 -> v2 : profil étudiant (directive V7.2). Ajout seulement.
-- Tables séparées de `items` : le déclencheur de révisions et l'index FTS
-- conserveraient sinon le texte d'une information que l'élève fait oublier.
CREATE TABLE profile_entries (
  id TEXT PRIMARY KEY NOT NULL,
  section TEXT NOT NULL,
  label TEXT NOT NULL,
  text TEXT NOT NULL,
  origin TEXT NOT NULL CHECK(origin IN ('declared','verified','observed')),
  status TEXT NOT NULL CHECK(status IN ('active','proposed','archived')),
  confidence REAL CHECK(confidence IS NULL OR confidence BETWEEN 0 AND 1),
  source TEXT NOT NULL,
  evidence TEXT NOT NULL CHECK(json_valid(evidence)),
  author TEXT NOT NULL CHECK(author IN ('user','claude','codex')),
  locked INTEGER NOT NULL,
  version INTEGER NOT NULL,
  createdAt TEXT NOT NULL,
  updatedAt TEXT NOT NULL
) STRICT;
-- Journal ajout seul : une ligne par version, avec l'acteur de la modification.
CREATE TABLE profile_history (
  seq INTEGER PRIMARY KEY,
  id TEXT NOT NULL,
  version INTEGER NOT NULL,
  action TEXT NOT NULL,
  actor TEXT NOT NULL,
  at TEXT NOT NULL,
  section TEXT NOT NULL,
  label TEXT NOT NULL,
  text TEXT NOT NULL,
  origin TEXT NOT NULL,
  status TEXT NOT NULL,
  confidence REAL,
  source TEXT NOT NULL,
  evidence TEXT NOT NULL,
  locked INTEGER NOT NULL
) STRICT;
CREATE INDEX profile_history_entry ON profile_history(id, version);
-- Empreintes sans contenu des informations oubliées, pour refuser leur réintroduction.
CREATE TABLE profile_forgotten (hash TEXT PRIMARY KEY NOT NULL, at TEXT NOT NULL) STRICT;
CREATE TABLE profile_settings (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL CHECK(json_valid(value))
) STRICT;
PRAGMA user_version = 2;
