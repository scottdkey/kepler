// API module for path: /accounts/{account_id}/stream/keys/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_signing_keys_delete_signing_keys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/keys/{identifier}");
    client.delete(&url).send().await?.json().await
}

