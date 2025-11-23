// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/script-settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_settings_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/script-settings");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_settings_patch_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/script-settings");
    client.patch(&url).send().await?.json().await
}

