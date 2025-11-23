// API module for path: /accounts/{account_id}/images/v1/keys/{signing_key_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_keys_add_signing_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/keys/{signing_key_name}");
    client.put(&url).send().await?.json().await
}

pub async fn cloudflare_images_keys_delete_signing_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/keys/{signing_key_name}");
    client.delete(&url).send().await?.json().await
}

