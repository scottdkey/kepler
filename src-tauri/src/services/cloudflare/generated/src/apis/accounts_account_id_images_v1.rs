// API module for path: /accounts/{account_id}/images/v1

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_list_images(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_images_upload_an_image_via_url(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1");
    client.post(&url).send().await?.json().await
}

