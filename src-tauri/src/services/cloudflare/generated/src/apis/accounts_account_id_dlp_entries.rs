// API module for path: /accounts/{account_id}/dlp/entries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_entries_list_all_entries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_entries_create_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries");
    client.post(&url).send().await?.json().await
}

