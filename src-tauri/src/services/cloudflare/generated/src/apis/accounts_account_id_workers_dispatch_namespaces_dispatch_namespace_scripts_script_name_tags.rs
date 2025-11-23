// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/tags

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_get_script_tags(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/tags");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_put_script_tags(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/tags");
    client.put(&url).send().await?.json().await
}

