'use strict';

const { DatabaseSync } = require('node:sqlite');

// The Rust application owns the schema, migrations, backups and every write.
// This adapter exposes only the columns required by the MCP server.
function openStore(path) {
  const db = new DatabaseSync(path, { readOnly: true, timeout: 3000 });
  try {
    db.exec('PRAGMA trusted_schema = OFF; PRAGMA query_only = ON');
    if (db.prepare('PRAGMA application_id').get().application_id !== 0x53444149 ||
        ![1, 2].includes(db.prepare('PRAGMA user_version').get().user_version)) {
      throw new Error('Bibliothèque StudyDesk inconnue ou version incompatible.');
    }
    const select = db.prepare(`
      SELECT id, kind, title, version, parentId, content, trashGroup IS NOT NULL AS deleted
      FROM items WHERE id = ?
    `);
    return {
      read(id) {
        const row = select.get(id);
        if (!row) throw new Error('Document indisponible.');
        return row;
      },
      close: () => db.close(),
    };
  } catch (error) {
    db.close();
    throw error;
  }
}

module.exports = { openStore };
