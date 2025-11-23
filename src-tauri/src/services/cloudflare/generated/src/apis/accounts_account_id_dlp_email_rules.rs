// API module for path: /accounts/{account_id}/dlp/email/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_email_scanner_list_all_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_email_scanner_create_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules");
    client.post(&url).send().await?.json().await
}

pub async fn dlp_email_scanner_update_rule_priorities(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules");
    client.patch(&url).send().await?.json().await
}

