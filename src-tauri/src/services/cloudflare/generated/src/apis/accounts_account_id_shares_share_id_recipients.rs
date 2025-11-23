// API module for path: /accounts/{account_id}/shares/{share_id}/recipients

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn share_recipients_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}/recipients");
    client.get(&url).send().await?.json().await
}

pub async fn share_recipient_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}/recipients");
    client.post(&url).send().await?.json().await
}

pub async fn share_recipients_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}/recipients");
    client.put(&url).send().await?.json().await
}

