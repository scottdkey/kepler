// API module for path: /accounts/{account_id}/dlp/profiles/{profile_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_profiles_get_dlp_profile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/{profile_id}");
    client.get(&url).send().await?.json().await
}

