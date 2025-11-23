// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/versions/{version_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_versions_get_version_detail(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/versions/{version_id}");
    client.get(&url).send().await?.json().await
}

