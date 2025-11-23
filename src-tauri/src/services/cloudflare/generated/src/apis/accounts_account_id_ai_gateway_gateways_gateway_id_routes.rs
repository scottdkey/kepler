// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_gateway_dynamic_routes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_post_gateway_dynamic_route(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes");
    client.post(&url).send().await?.json().await
}

