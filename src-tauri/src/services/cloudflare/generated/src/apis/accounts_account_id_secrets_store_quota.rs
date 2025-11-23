// API module for path: /accounts/{account_id}/secrets_store/quota

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_quota(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/quota");
    client.get(&url).send().await?.json().await
}

