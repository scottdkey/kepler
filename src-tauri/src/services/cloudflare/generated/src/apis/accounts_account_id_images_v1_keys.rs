// API module for path: /accounts/{account_id}/images/v1/keys

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_keys_list_signing_keys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/keys");
    client.get(&url).send().await?.json().await
}

