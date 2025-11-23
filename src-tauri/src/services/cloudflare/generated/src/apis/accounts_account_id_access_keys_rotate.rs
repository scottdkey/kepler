// API module for path: /accounts/{account_id}/access/keys/rotate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_key_configuration_rotate_access_keys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/keys/rotate");
    client.post(&url).send().await?.json().await
}

