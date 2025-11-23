// API module for path: /accounts/{account_id}/dlp/email/account_mapping

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_email_scanner_get_account_mapping(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/account_mapping");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_email_scanner_create_account_mapping(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/account_mapping");
    client.post(&url).send().await?.json().await
}

