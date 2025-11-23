// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/settings");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_patch_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/settings");
    client.patch(&url).send().await?.json().await
}

