// API module for path: /accounts/{account_id}/workers/durable_objects/namespaces

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn durable_objects_namespace_list_namespaces(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/durable_objects/namespaces");
    client.get(&url).send().await?.json().await
}

