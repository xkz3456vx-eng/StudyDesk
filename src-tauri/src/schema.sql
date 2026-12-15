CREATE TABLE items (
  seq INTEGER PRIMARY KEY, id TEXT UNIQUE NOT NULL, kind TEXT NOT NULL,
  parentId TEXT REFERENCES items(id), title TEXT NOT NULL,
  color TEXT NOT NULL, icon TEXT NOT NULL, year TEXT NOT NULL, due TEXT NOT NULL,
  done INTEGER NOT NULL, meta TEXT NOT NULL CHECK(json_valid(meta)),
  version INTEGER NOT NULL, createdAt TEXT NOT NULL, updatedAt TEXT NOT NULL,
  content TEXT NOT NULL, trashGroup TEXT
) STRICT;
CREATE INDEX parent ON items(parentId);
CREATE INDEX trash ON items(trashGroup);
CREATE INDEX recent ON items(updatedAt DESC);
CREATE TABLE revisions AS SELECT * FROM items WHERE 0;
CREATE UNIQUE INDEX revision ON revisions(id, version);
CREATE TRIGGER keep_revision BEFORE UPDATE ON items BEGIN
  INSERT INTO revisions SELECT * FROM items WHERE id = OLD.id;
END;
CREATE VIEW snapshots AS SELECT * FROM items UNION ALL SELECT * FROM revisions;
CREATE VIRTUAL TABLE idx USING fts5(title, body, tokenize='unicode61 remove_diacritics 2');
PRAGMA application_id = 0x53444149;
PRAGMA user_version = 1;
