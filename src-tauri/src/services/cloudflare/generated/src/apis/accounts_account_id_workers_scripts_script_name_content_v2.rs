// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/content/v2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_get_content(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/content/v2");
    client.get(&url).send().await?.json().await
}

