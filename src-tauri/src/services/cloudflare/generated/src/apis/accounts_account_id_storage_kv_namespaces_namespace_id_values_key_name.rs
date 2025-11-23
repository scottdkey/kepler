// API module for path: /accounts/{account_id}/storage/kv/namespaces/{namespace_id}/values/{key_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_read_key_value_pair(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/values/{key_name}");
    client.get(&url).send().await?.json().await
}

pub async fn workers_kv_namespace_write_key_value_pair_with_metadata(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/values/{key_name}");
    client.put(&url).send().await?.json().await
}

pub async fn workers_kv_namespace_delete_key_value_pair(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/values/{key_name}");
    client.delete(&url).send().await?.json().await
}

