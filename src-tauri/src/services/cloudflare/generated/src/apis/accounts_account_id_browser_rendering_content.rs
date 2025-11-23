// API module for path: /accounts/{account_id}/browser-rendering/content

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn brapi_post_Content(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/browser-rendering/content");
    client.post(&url).send().await?.json().await
}

