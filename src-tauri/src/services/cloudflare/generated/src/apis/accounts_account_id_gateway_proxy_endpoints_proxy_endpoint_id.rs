// API module for path: /accounts/{account_id}/gateway/proxy_endpoints/{proxy_endpoint_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_proxy_endpoints_proxy_endpoint_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/proxy_endpoints/{proxy_endpoint_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_proxy_endpoints_delete_proxy_endpoint(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/proxy_endpoints/{proxy_endpoint_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_proxy_endpoints_update_proxy_endpoint(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/proxy_endpoints/{proxy_endpoint_id}");
    client.patch(&url).send().await?.json().await
}

