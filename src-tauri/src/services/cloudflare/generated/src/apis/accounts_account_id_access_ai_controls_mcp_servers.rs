// API module for path: /accounts/{account_id}/access/ai-controls/mcp/servers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mcp_portals_api_list_servers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers");
    client.get(&url).send().await?.json().await
}

pub async fn mcp_portals_api_create_servers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/servers");
    client.post(&url).send().await?.json().await
}

