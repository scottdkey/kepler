use anyhow::Result;
use serde::Serialize;
use sqlx::{sqlite::SqlitePool, Row};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// Database manager for local SQLite database
/// Uses sqlx (same library as Tauri's SQL plugin) for compatibility
pub struct Database {
    pool: Arc<SqlitePool>,
}

impl Database {
    /// Initialize database at the app's data directory
    pub async fn init(app_handle: &AppHandle) -> Result<Self> {
        // Use Tauri's path API for mobile platforms, fallback to dirs for desktop
        let database_url = if cfg!(any(target_os = "android", target_os = "ios")) {
            // On mobile, use Tauri's app data directory
            // In Tauri 2.x, use the path resolver from the app handle
            // Try to get the app data directory, but if it fails, use an in-memory database as fallback
            match app_handle.path().app_data_dir() {
                Ok(app_data_dir) => {
                    std::fs::create_dir_all(&app_data_dir).map_err(|e| {
                        anyhow::anyhow!("Failed to create app data directory: {}", e)
                    })?;
                    let db_path = app_data_dir.join("kepler.db");
                    format!("sqlite:{}", db_path.display())
                }
                Err(e) => {
                    eprintln!("Warning: Failed to get app data directory on mobile: {}. Using in-memory database as fallback.", e);
                    // Use in-memory database as fallback
                    "sqlite::memory:".to_string()
                }
            }
        } else {
            // On desktop, use dirs crate
            let app_data_dir = dirs::data_dir()
                .ok_or_else(|| anyhow::anyhow!("Failed to get data directory"))?
                .join("kepler");

            std::fs::create_dir_all(&app_data_dir)
                .map_err(|e| anyhow::anyhow!("Failed to create app data directory: {}", e))?;

            let db_path = app_data_dir.join("kepler.db");
            format!("sqlite:{}", db_path.display())
        };

        let pool = SqlitePool::connect(&database_url)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to open database: {}", e))?;

        // Initialize schema
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS sync_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_name TEXT NOT NULL,
                last_synced_at INTEGER NOT NULL,
                sync_token TEXT,
                UNIQUE(table_name)
            )",
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS sync_queue (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                table_name TEXT NOT NULL,
                record_id TEXT NOT NULL,
                operation TEXT NOT NULL,
                data TEXT,
                created_at INTEGER NOT NULL,
                synced_at INTEGER
            )",
        )
        .execute(&pool)
        .await?;

        // Create index for sync queue
        sqlx::query(
            "CREATE INDEX IF NOT EXISTS idx_sync_queue_table_record ON sync_queue(table_name, record_id)"
        )
        .execute(&pool)
        .await?;

        Ok(Self {
            pool: Arc::new(pool),
        })
    }
    /// Get pending sync items
    pub async fn get_pending_sync_items(&self) -> Result<Vec<SyncItem>> {
        let rows = sqlx::query(
            "SELECT id, table_name, record_id, operation, data, created_at FROM sync_queue WHERE synced_at IS NULL ORDER BY created_at"
        )
        .fetch_all(&*self.pool)
        .await?;

        let mut items = Vec::new();
        for row in rows {
            items.push(SyncItem {
                id: row.get(0),
                table_name: row.get(1),
                record_id: row.get(2),
                operation: row.get(3),
                data: row.get(4),
                created_at: row.get(5),
            });
        }

        Ok(items)
    }

    /// Mark sync item as synced
    pub async fn mark_sync_item_synced(&self, id: i64) -> Result<()> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        sqlx::query("UPDATE sync_queue SET synced_at = ? WHERE id = ?")
            .bind(now)
            .bind(id)
            .execute(&*self.pool)
            .await?;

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
