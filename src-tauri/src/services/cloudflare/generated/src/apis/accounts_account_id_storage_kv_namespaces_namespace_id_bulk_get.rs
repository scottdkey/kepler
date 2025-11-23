// API module for path: /accounts/{account_id}/storage/kv/namespaces/{namespace_id}/bulk/get

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_get_multiple_key_value_pairs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/bulk/get");
    client.post(&url).send().await?.json().await
}

