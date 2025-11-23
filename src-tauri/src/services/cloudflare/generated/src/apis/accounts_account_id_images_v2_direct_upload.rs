// API module for path: /accounts/{account_id}/images/v2/direct_upload

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_create_authenticated_direct_upload_url_v_2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v2/direct_upload");
    client.post(&url).send().await?.json().await
}

