// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_get_gateway_dynamic_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_delete_gateway_dynamic_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}");
    client.delete(&url).send().await?.json().await
}

pub async fn aig_config_update_gateway_dynamic_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}");
    client.patch(&url).send().await?.json().await
}

