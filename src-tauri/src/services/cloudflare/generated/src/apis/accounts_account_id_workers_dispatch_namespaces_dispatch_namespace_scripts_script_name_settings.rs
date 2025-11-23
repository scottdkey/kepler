// API module for path: /accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_get_script_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/settings");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_patch_script_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces/{dispatch_namespace}/scripts/{script_name}/settings");
    client.patch(&url).send().await?.json().await
}

