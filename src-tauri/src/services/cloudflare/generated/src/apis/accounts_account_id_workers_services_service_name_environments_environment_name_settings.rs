// API module for path: /accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_environment_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/settings");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_environment_patch_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/services/{service_name}/environments/{environment_name}/settings");
    client.patch(&url).send().await?.json().await
}

