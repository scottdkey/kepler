// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_list_script_secrets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_put_script_secrets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets");
    client.put(&url).send().await?.json().await
}

