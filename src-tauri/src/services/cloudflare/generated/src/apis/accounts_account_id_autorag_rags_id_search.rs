// API module for path: /accounts/{account_id}/autorag/rags/{id}/search

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn autorag_config_search(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/autorag/rags/{id}/search");
    client.post(&url).send().await?.json().await
}

