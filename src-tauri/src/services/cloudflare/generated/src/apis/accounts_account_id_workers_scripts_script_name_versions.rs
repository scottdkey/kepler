// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/versions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_versions_list_versions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/versions");
    client.get(&url).send().await?.json().await
}

pub async fn worker_versions_upload_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/versions");
    client.post(&url).send().await?.json().await
}

