// API module for path: /accounts/{account_id}/storage/kv/namespaces/{namespace_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_get_a_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}");
    client.get(&url).send().await?.json().await
}

pub async fn workers_kv_namespace_rename_a_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}");
    client.put(&url).send().await?.json().await
}

pub async fn workers_kv_namespace_remove_a_namespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}");
    client.delete(&url).send().await?.json().await
}

