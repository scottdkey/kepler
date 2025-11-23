// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/url/{provider}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_get_gateway_url(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/url/{provider}");
    client.get(&url).send().await?.json().await
}

