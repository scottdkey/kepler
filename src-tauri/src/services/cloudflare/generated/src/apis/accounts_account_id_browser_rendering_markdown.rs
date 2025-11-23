// API module for path: /accounts/{account_id}/browser-rendering/markdown

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn brapi_post_Markdown(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/browser-rendering/markdown");
    client.post(&url).send().await?.json().await
}

