// API module for path: /accounts/{account_id}/dlp/entries/predefined

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_entries_create_predefined_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/predefined");
    client.post(&url).send().await?.json().await
}

