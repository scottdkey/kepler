// API module for path: /accounts/{account_id}/gateway/apps/review_status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_applications_review_status_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/apps/review_status");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_applications_review_status_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/apps/review_status");
    client.put(&url).send().await?.json().await
}

