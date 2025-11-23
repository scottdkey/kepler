// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets/{secret_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_get_script_secrets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets/{secret_name}");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_delete_script_secret(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/secrets/{secret_name}");
    client.delete(&url).send().await?.json().await
}

