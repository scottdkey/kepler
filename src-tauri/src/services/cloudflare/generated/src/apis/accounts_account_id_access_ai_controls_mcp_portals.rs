// API module for path: /accounts/{account_id}/access/ai-controls/mcp/portals

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn mcp_portals_api_list_portals(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/portals");
    client.get(&url).send().await?.json().await
}

pub async fn mcp_portals_api_create_portals(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/ai-controls/mcp/portals");
    client.post(&url).send().await?.json().await
}

