// API module for path: /accounts/{account_id}/storage/kv/namespaces/{namespace_id}/metadata/{key_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_kv_namespace_read_the_metadata_for_a_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/metadata/{key_name}");
    client.get(&url).send().await?.json().await
}

