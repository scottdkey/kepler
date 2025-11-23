// API module for path: /accounts/{account_id}/storage/kv/namespaces/{namespace_id}/bulk/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_delete_multiple_key_value_pairs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/bulk/delete");
    client.post(&url).send().await?.json().await
}

