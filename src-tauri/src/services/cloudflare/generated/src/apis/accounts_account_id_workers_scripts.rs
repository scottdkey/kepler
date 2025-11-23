// API module for path: /accounts/{account_id}/workers/scripts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_list_workers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts");
    client.get(&url).send().await?.json().await
}

