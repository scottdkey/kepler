// API module for path: /accounts/{account_id}/dlp/profiles/predefined/{profile_id}/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_profiles_get_predefined_profile_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}/config");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_profiles_create_predefined_profile_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}/config");
    client.post(&url).send().await?.json().await
}

pub async fn dlp_profiles_update_predefined_profile_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined/{profile_id}/config");
    client.put(&url).send().await?.json().await
}

