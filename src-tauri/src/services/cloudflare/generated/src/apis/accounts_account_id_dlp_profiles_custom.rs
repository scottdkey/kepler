// API module for path: /accounts/{account_id}/dlp/profiles/custom

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_profiles_list_all_custom_profiles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/custom");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_profiles_create_custom_profiles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/custom");
    client.post(&url).send().await?.json().await
}

