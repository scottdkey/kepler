use anyhow::Result;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{path::BaseDirectory, AppHandle};

/// Database manager for local SQLite database
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Initialize database at the app's data directory
    pub fn init(_app_handle: &AppHandle) -> Result<Self> {
        // For now, use a local data directory
        // TODO: Use Tauri's path API when available
        let app_data_dir = dirs::data_dir()
            .ok_or_else(|| anyhow::anyhow!("Failed to get data directory"))?
            .join("kepler");

        std::fs::create_dir_all(&app_data_dir)?;

        let db_path = app_data_dir.join("kepler.db");
        let conn = Connection::open(&db_path)?;

        // Initialize schema
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sync_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_name TEXT NOT NULL,
                last_synced_at INTEGER NOT NULL,
                sync_token TEXT,
                UNIQUE(table_name)
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS sync_queue (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_name TEXT NOT NULL,
                record_id TEXT NOT NULL,
                operation TEXT NOT NULL,
                data TEXT,
                created_at INTEGER NOT NULL,
                synced_at INTEGER
            )",
            [],
        )?;

        // Create index for sync queue
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_sync_queue_table_record ON sync_queue(table_name, record_id)",
            [],
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Get connection for custom queries
    pub fn conn(&self) -> Arc<Mutex<Connection>> {
        self.conn.clone()
    }

    /// Mark a table as synced
    pub fn mark_table_synced(&self, table_name: &str, sync_token: Option<&str>) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        conn.execute(
            "INSERT OR REPLACE INTO sync_metadata (table_name, last_synced_at, sync_token) VALUES (?1, ?2, ?3)",
            params![table_name, now, sync_token],
        )?;

        Ok(())
    }

    /// Get last sync time for a table
    pub fn get_last_sync_time(&self, table_name: &str) -> Result<Option<i64>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT last_synced_at FROM sync_metadata WHERE table_name = ?1")?;

        let mut rows = stmt.query_map(params![table_name], |row| Ok(row.get::<_, i64>(0)?))?;

        if let Some(row) = rows.next() {
            Ok(Some(row?))
        } else {
            Ok(None)
        }
    }

    /// Add item to sync queue
    pub fn queue_sync(
        &self,
        table_name: &str,
        record_id: &str,
        operation: &str,
        data: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        conn.execute(
            "INSERT INTO sync_queue (table_name, record_id, operation, data, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![table_name, record_id, operation, data, now],
        )?;

        Ok(())
    }

    /// Get pending sync items
    pub fn get_pending_sync_items(&self) -> Result<Vec<SyncItem>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, table_name, record_id, operation, data, created_at FROM sync_queue WHERE synced_at IS NULL ORDER BY created_at"
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(SyncItem {
                id: row.get(0)?,
                table_name: row.get(1)?,
                record_id: row.get(2)?,
                operation: row.get(3)?,
                data: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }

        Ok(items)
    }

    /// Mark sync item as synced
    pub fn mark_sync_item_synced(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        conn.execute(
            "UPDATE sync_queue SET synced_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncItem {
    pub id: i64,
    pub table_name: String,
    pub record_id: String,
    pub operation: String,
    pub data: Option<String>,
    pub created_at: i64,
}
