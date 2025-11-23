// API module for path: /accounts/{account_id}/dlp/entries/integration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_entries_create_integration_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/integration");
    client.post(&url).send().await?.json().await
}

