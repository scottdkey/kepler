// API module for path: /accounts/{account_id}/workers/durable_objects/namespaces/{id}/objects

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn durable_objects_namespace_list_objects(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/durable_objects/namespaces/{id}/objects");
    client.get(&url).send().await?.json().await
}

