// API module for path: /accounts/{account_id}/images/v2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_list_images_v2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v2");
    client.get(&url).send().await?.json().await
}

