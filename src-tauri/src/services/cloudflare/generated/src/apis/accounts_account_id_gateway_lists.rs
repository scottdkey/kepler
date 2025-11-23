// API module for path: /accounts/{account_id}/gateway/lists

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_lists_list_zero_trust_lists(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_lists_create_zero_trust_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/lists");
    client.post(&url).send().await?.json().await
}

