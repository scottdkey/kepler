// API module for path: /accounts/{account_id}/calls/turn_keys

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn calls_turn_key_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/turn_keys");
    client.get(&url).send().await?.json().await
}

pub async fn calls_turn_key_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/turn_keys");
    client.post(&url).send().await?.json().await
}

