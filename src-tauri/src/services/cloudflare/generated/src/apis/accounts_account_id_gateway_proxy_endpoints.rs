// API module for path: /accounts/{account_id}/gateway/proxy_endpoints

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_proxy_endpoints_list_proxy_endpoints(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/proxy_endpoints");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_proxy_endpoints_create_proxy_endpoint(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/proxy_endpoints");
    client.post(&url).send().await?.json().await
}

