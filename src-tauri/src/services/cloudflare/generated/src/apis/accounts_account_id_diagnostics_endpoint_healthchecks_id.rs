// API module for path: /accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn diagnostics_endpoint_healthcheck_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn diagnostics_endpoint_healthcheck_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn diagnostics_endpoint_healthcheck_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}");
    client.delete(&url).send().await?.json().await
}

