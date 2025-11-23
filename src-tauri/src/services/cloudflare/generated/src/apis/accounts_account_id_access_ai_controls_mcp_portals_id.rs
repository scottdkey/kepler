// API module for path: /accounts/{account_id}/access/ai-controls/mcp/portals/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mcp_portals_api_fetch_gateways(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/portals/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn mcp_portals_api_update_portals(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/portals/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn mcp_portals_api_delete_portals(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/portals/{id}");
    client.delete(&url).send().await?.json().await
}

