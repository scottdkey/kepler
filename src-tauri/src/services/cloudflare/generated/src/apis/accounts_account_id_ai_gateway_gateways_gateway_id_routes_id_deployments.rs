// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}/deployments

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_gateway_dynamic_route_deployments(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}/deployments");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_post_gateway_dynamic_route_deployment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/routes/{id}/deployments");
    client.post(&url).send().await?.json().await
}

