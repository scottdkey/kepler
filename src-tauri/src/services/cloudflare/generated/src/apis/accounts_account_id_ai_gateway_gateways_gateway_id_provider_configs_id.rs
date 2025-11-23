// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/provider_configs/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_update_providers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/provider_configs/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn aig_config_delete_providers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/provider_configs/{id}");
    client.delete(&url).send().await?.json().await
}

