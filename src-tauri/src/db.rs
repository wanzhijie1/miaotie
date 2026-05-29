use rusqlite::{params, Connection, Result as SqlResult};
use std::path::PathBuf;
use std::sync::Mutex;
use crate::models::Note;

pub struct Db(Mutex<Connection>);

impl Db {
    pub fn new(app_data_dir: PathBuf) -> Self {
        let db_path = app_data_dir.join("miaotie.db");
        let conn = Connection::open(&db_path).expect("Failed to open database");
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .expect("Failed to set pragmas");
        Self(Mutex::new(conn))
    }

    pub fn init_tables(&self) -> SqlResult<()> {
        let conn = self.0.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL DEFAULT '',
                color TEXT NOT NULL DEFAULT 'yellow',
                position_x REAL NOT NULL DEFAULT 100,
                position_y REAL NOT NULL DEFAULT 100,
                width REAL NOT NULL DEFAULT 280,
                height REAL NOT NULL DEFAULT 320,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_minimized INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                sync_status TEXT NOT NULL DEFAULT 'pending',
                deleted INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS user (
                id TEXT PRIMARY KEY,
                email TEXT NOT NULL,
                token TEXT NOT NULL,
                last_sync_at TEXT
            );"
        )?;
        Ok(())
    }

    pub fn get_all_notes(&self) -> SqlResult<Vec<Note>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, content, color, position_x, position_y, width, height,
                    is_pinned, is_minimized, created_at, updated_at, sync_status, deleted
             FROM notes WHERE deleted = 0 ORDER BY created_at DESC"
        )?;
        let notes = stmt.query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                color: row.get(3)?,
                position_x: row.get(4)?,
                position_y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                is_pinned: row.get::<_, i32>(8)? != 0,
                is_minimized: row.get::<_, i32>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                sync_status: row.get(12)?,
                deleted: row.get::<_, i32>(13)? != 0,
            })
        })?;
        notes.collect()
    }

    pub fn create_note(&self, note: &Note) -> SqlResult<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT INTO notes (id, title, content, color, position_x, position_y, width, height,
                               is_pinned, is_minimized, created_at, updated_at, sync_status, deleted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                note.id, note.title, note.content, note.color,
                note.position_x, note.position_y, note.width, note.height,
                note.is_pinned as i32, note.is_minimized as i32,
                note.created_at, note.updated_at, note.sync_status, note.deleted as i32
            ],
        )?;
        Ok(())
    }

    pub fn update_note(&self, note: &Note) -> SqlResult<()> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "UPDATE notes SET title=?2, content=?3, color=?4, position_x=?5, position_y=?6,
             width=?7, height=?8, is_pinned=?9, is_minimized=?10, updated_at=?11, sync_status=?12
             WHERE id=?1",
            params![
                note.id, note.title, note.content, note.color,
                note.position_x, note.position_y, note.width, note.height,
                note.is_pinned as i32, note.is_minimized as i32,
                note.updated_at, note.sync_status
            ],
        )?;
        Ok(())
    }

    pub fn delete_note(&self, id: &str) -> SqlResult<()> {
        let conn = self.0.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE notes SET deleted=1, updated_at=?2, sync_status='pending' WHERE id=?1",
            params![id, now],
        )?;
        Ok(())
    }

    pub fn get_note(&self, id: &str) -> SqlResult<Option<Note>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, content, color, position_x, position_y, width, height,
                    is_pinned, is_minimized, created_at, updated_at, sync_status, deleted
             FROM notes WHERE id=?1 AND deleted=0"
        )?;
        let note = stmt.query_row(params![id], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                color: row.get(3)?,
                position_x: row.get(4)?,
                position_y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                is_pinned: row.get::<_, i32>(8)? != 0,
                is_minimized: row.get::<_, i32>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                sync_status: row.get(12)?,
                deleted: row.get::<_, i32>(13)? != 0,
            })
        }).ok();
        Ok(note)
    }
}
