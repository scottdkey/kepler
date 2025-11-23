// API module for path: /accounts/{account_id}/dlp/email/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_email_scanner_get_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_email_scanner_update_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules/{rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_email_scanner_delete_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/email/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

