// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Declare all modules (shared with lib.rs)
mod config;
mod services;
mod utils;
mod db;

use config::Config;
use services::unraid::UnraidService;
use tauri::{Manager, State};
use std::sync::Arc;

struct ServerState {
    config: Arc<Config>,
    db: Arc<db::Database>,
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
    let server_config = state.config
        .get_server_config(&server_name)
        .ok_or_else(|| format!("Server {} not found", server_name))?;

    serde_json::to_value(server_config)
        .map_err(|e| format!("Failed to serialize server config: {}", e))
}

/// Execute a GraphQL query on an Unraid server
#[tauri::command]
async fn execute_unraid_query(
    state: State<'_, ServerState>,
    server_name: String,
    query_name: String,
    variables: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    UnraidService::execute_query(&state.config, &server_name, &query_name, variables)
        .await
        .map_err(|e| format!("Query execution failed: {}", e))
}

/// Execute a GraphQL mutation on an Unraid server
#[tauri::command]
async fn execute_unraid_mutation(
    state: State<'_, ServerState>,
    server_name: String,
    mutation_name: String,
    variables: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    UnraidService::execute_mutation(&state.config, &server_name, &mutation_name, variables)
        .await
        .map_err(|e| format!("Mutation execution failed: {}", e))
}

/// List all available queries for a server
#[tauri::command]
async fn list_unraid_queries(
    state: State<'_, ServerState>,
    server_name: String,
) -> Result<Vec<String>, String> {
    UnraidService::list_queries(&state.config, &server_name)
        .await
        .map_err(|e| format!("Failed to list queries: {}", e))
}

/// List all available mutations for a server
#[tauri::command]
async fn list_unraid_mutations(
    state: State<'_, ServerState>,
    server_name: String,
) -> Result<Vec<String>, String> {
    UnraidService::list_mutations(&state.config, &server_name)
        .await
        .map_err(|e| format!("Failed to list mutations: {}", e))
}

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
    let pending_items = state.db.get_pending_sync_items()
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
            Ok(result) => {
                // Mark items as synced
                for item in &pending_items {
                    if let Err(e) = state.db.mark_sync_item_synced(item.id) {
                        eprintln!("Warning: Failed to mark sync item {} as synced: {}", item.id, e);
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
    
    response.json().await
        .map_err(|e| format!("Failed to parse response: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Load configuration
    let config = Config::load().expect("Failed to load configuration");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize database
            let db = Arc::new(db::Database::init(app.handle())
                .expect("Failed to initialize database"));
            
            app.manage(ServerState {
                config: Arc::new(config),
                db,
            });
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_servers,
            get_server_config,
            execute_unraid_query,
            execute_unraid_mutation,
            list_unraid_queries,
            list_unraid_mutations,
            introspect_unraid_schema,
            sync_with_servers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

