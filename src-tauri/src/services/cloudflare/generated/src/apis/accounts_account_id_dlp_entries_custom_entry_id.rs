// API module for path: /accounts/{account_id}/dlp/entries/custom/{entry_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_entries_update_custom_entry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/entries/custom/{entry_id}");
    client.put(&url).send().await?.json().await
}

