// API module for path: /accounts/{account_id}/dlp/entries/{entry_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_entries_get_dlp_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/{entry_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_entries_update_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/{entry_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_entries_delete_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/{entry_id}");
    client.delete(&url).send().await?.json().await
}

