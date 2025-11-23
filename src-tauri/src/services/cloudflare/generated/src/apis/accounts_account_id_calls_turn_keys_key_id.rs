// API module for path: /accounts/{account_id}/calls/turn_keys/{key_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn calls_retrieve_turn_key_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/turn_keys/{key_id}");
    client.get(&url).send().await?.json().await
}

pub async fn calls_update_turn_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/turn_keys/{key_id}");
    client.put(&url).send().await?.json().await
}

pub async fn calls_delete_turn_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/calls/turn_keys/{key_id}");
    client.delete(&url).send().await?.json().await
}

