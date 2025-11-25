// Note: windows_subsystem attribute should be in main.rs, not here

// Use modules from the library crate
use crate::config;
use crate::services;

// Use db module from library
use crate::db;

use config::Config;
use services::unraid::UnraidService;
use std::sync::Arc;
use tauri::{Manager, State};

struct ServerState {
    config: Arc<Config>,
    db: Option<Arc<db::Database>>, // Make database optional on mobile
}

// Tauri commands to expose to frontend - only safe, read-only operations
// Deployment and CLI operations are kept separate

/// List all configured servers
#[tauri::command]
async fn list_servers(state: State<'_, ServerState>) -> Result<Vec<String>, String> {
    Ok(state.config.servers.clone())
}

/// Get server configuration
#[tauri::command]
async fn get_server_config(
    state: State<'_, ServerState>,
    server_name: String,
) -> Result<serde_json::Value, String> {
    let server_config = state
        .config
        .get_server_config(&server_name)
        .ok_or_else(|| format!("Server {} not found", server_name))?;

    serde_json::to_value(server_config)
        .map_err(|e| format!("Failed to serialize server config: {}", e))
}

// Note: Individual query/mutation execution is handled by generated commands in
// services/unraid/gen/tauri_commands.rs. Use introspection to get available operations.

/// Introspect the GraphQL schema for a server
#[tauri::command]
async fn introspect_unraid_schema(
    state: State<'_, ServerState>,
    server_name: String,
) -> Result<serde_json::Value, String> {
    UnraidService::introspect(&state.config, &server_name)
        .await
        .map_err(|e| format!("Failed to introspect schema: {}", e))
}

/// Sync local database with kepler server(s) with failover support
#[tauri::command]
async fn sync_with_servers(
    state: State<'_, ServerState>,
    server_urls: Vec<String>,
) -> Result<serde_json::Value, String> {
    // Get pending sync items
    let db = state.db.as_ref().ok_or_else(|| "Database not initialized".to_string())?;
    let pending_items = db
        .get_pending_sync_items()
        .await
        .map_err(|e| format!("Failed to get pending sync items: {}", e))?;

    if pending_items.is_empty() {
        return Ok(serde_json::json!({
            "synced": true,
            "items_synced": 0,
            "server_used": None::<String>
        }));
    }

    // Try each server URL in order until one succeeds (failover)
    let mut last_error = None;
    for server_url in &server_urls {
        match sync_to_server(server_url, &pending_items).await {
            Ok(_) => {
                // Mark items as synced
                for item in &pending_items {
                    if let Err(e) = db.mark_sync_item_synced(item.id).await {
                        eprintln!(
                            "Warning: Failed to mark sync item {} as synced: {}",
                            item.id, e
                        );
                    }
                }

                return Ok(serde_json::json!({
                    "synced": true,
                    "items_synced": pending_items.len(),
                    "server_used": server_url
                }));
            }
            Err(e) => {
                last_error = Some(e);
                continue; // Try next server
            }
        }
    }

    // All servers failed
    Err(format!(
        "Failed to sync to any kepler server. Last error: {}",
        last_error.unwrap_or_else(|| "Unknown error".to_string())
    ))
}

/// Helper function to sync to a single kepler server
async fn sync_to_server(
    server_url: &str,
    pending_items: &[db::SyncItem],
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let sync_url = format!("{}/api/sync", server_url.trim_end_matches('/'));

    let payload = serde_json::json!({
        "items": pending_items
    });

    let response = client
        .post(&sync_url)
        .json(&payload)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server returned error: {}", response.status()));
    }

    response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load configuration - use minimal config if loading fails (common on iOS)
    let config = Config::load().unwrap_or_else(|e| {
        eprintln!(
            "Warning: Failed to load configuration: {}. Using minimal config.",
            e
        );
        crate::config::create_minimal_config(
            None, // ssh_user - will default to "root"
            None, // base_domain - will default to "example.com"
            None, // ssh_key_path
            None, // compose_dir - will default to "/opt/compose"
            None, // backup_dir
            None, // caddy_acme_email
            9000, // portainer_port
        )
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .setup(|app| {
            let app_handle = app.handle().clone();
            let config_clone = Arc::new(config);

            // Initialize database - handle errors gracefully
            // On mobile platforms, the path API may not be fully available during setup
            // The database init function now uses in-memory fallback on mobile if path API fails
            // On mobile, allow app to start even if database initialization fails initially
            let db_result = tauri::async_runtime::block_on(db::Database::init(&app_handle));
            
            let db = match db_result {
                Ok(database) => Some(Arc::new(database)),
                Err(e) => {
                    eprintln!("Warning: Failed to initialize database: {}", e);
                    #[cfg(not(any(target_os = "android", target_os = "ios")))]
                    {
                        // On desktop, database is required
                        return Err(format!("Failed to initialize database: {}", e).into());
                    }
                    #[cfg(any(target_os = "android", target_os = "ios"))]
                    {
                        // On mobile, allow app to start without database
                        // Database will be initialized later when needed
                        eprintln!("App will start without database. Database features will not be available.");
                        None
                    }
                }
            };

            // Check if we need to retry database initialization on mobile (before moving db)
            #[cfg(any(target_os = "android", target_os = "ios"))]
            let should_retry_db = db.is_none();
            
            app_handle.manage(ServerState {
                config: config_clone,
                db,
            });
            
            // On mobile, try to initialize database asynchronously after app starts
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if should_retry_db {
                let app_handle_clone = app_handle.clone();
                tauri::async_runtime::spawn(async move {
                    // Wait a bit for the app to fully initialize
                    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                    
                    // Try to initialize database again
                    match db::Database::init(&app_handle_clone).await {
                        Ok(_database) => {
                            eprintln!("Database initialized successfully after app start");
                            // Note: We can't update the managed state here, but at least the database is initialized
                            // The next time the app restarts, it should work
                        }
                        Err(e) => {
                            eprintln!("Warning: Database initialization still failed after app start: {}", e);
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_servers,
            get_server_config,
            introspect_unraid_schema,
            sync_with_servers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
