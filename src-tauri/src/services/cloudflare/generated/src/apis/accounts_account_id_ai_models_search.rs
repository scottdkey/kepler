// API module for path: /accounts/{account_id}/ai/models/search

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_search_model(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/models/search");
    client.get(&url).send().await?.json().await
}

