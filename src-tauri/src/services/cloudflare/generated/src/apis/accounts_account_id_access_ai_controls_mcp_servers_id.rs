// API module for path: /accounts/{account_id}/access/ai-controls/mcp/servers/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mcp_portals_api_fetch_servers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn mcp_portals_api_update_servers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn mcp_portals_api_delete_servers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers/{id}");
    client.delete(&url).send().await?.json().await
}

