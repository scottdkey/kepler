// API module for path: /accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}/duplicate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_duplicate_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}/duplicate");
    client.post(&url).send().await?.json().await
}

