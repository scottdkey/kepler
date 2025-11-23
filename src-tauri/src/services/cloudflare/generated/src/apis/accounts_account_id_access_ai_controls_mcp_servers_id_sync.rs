// API module for path: /accounts/{account_id}/access/ai-controls/mcp/servers/{id}/sync

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mcp_portals_api_sync_server(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers/{id}/sync");
    client.post(&url).send().await?.json().await
}

