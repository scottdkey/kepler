// API module for path: /accounts/{account_id}/dlp/profiles/predefined/{profile_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_profiles_get_predefined_profile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_profiles_update_predefined_profile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_profiles_delete_predefined_profile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}");
    client.delete(&url).send().await?.json().await
}

