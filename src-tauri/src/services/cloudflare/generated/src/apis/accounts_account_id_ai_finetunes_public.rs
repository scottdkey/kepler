// API module for path: /accounts/{account_id}/ai/finetunes/public

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_list_public_finetunes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/finetunes/public");
    client.get(&url).send().await?.json().await
}

