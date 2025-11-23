// API module for path: /accounts/{account_id}/stream/keys

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_signing_keys_list_signing_keys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/keys");
    client.get(&url).send().await?.json().await
}

pub async fn stream_signing_keys_create_signing_keys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/keys");
    client.post(&url).send().await?.json().await
}

