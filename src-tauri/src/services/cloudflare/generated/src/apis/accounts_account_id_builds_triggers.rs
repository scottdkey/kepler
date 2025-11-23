// API module for path: /accounts/{account_id}/builds/triggers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn createTrigger(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers");
    client.post(&url).send().await?.json().await
}

