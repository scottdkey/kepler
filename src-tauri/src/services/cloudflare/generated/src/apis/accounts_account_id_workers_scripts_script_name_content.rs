// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/content

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_put_content(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/content");
    client.put(&url).send().await?.json().await
}

