// API module for path: /accounts/{account_id}/ai/tomarkdown

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_to_markdown(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/tomarkdown");
    client.post(&url).send().await?.json().await
}

