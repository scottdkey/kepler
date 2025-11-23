// API module for path: /accounts/{account_id}/dlp/profiles/predefined

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_profiles_create_predefined_profile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/profiles/predefined");
    client.post(&url).send().await?.json().await
}

