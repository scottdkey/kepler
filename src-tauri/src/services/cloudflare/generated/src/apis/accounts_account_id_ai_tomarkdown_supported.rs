// API module for path: /accounts/{account_id}/ai/tomarkdown/supported

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_get_to_markdown_supported(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/tomarkdown/supported");
    client.get(&url).send().await?.json().await
}

