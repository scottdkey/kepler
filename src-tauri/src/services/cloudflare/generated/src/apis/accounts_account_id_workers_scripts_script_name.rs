// API module for path: /accounts/{account_id}/workers/scripts/{script_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_download_worker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_upload_worker_module(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}");
    client.put(&url).send().await?.json().await
}

pub async fn worker_script_delete_worker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}");
    client.delete(&url).send().await?.json().await
}

