// API module for path: /accounts/{account_id}/storage/kv/namespaces

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_list_namespaces(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces");
    client.get(&url).send().await?.json().await
}

pub async fn workers_kv_namespace_create_a_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces");
    client.post(&url).send().await?.json().await
}

