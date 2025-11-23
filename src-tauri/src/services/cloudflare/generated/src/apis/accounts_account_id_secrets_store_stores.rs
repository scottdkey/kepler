// API module for path: /accounts/{account_id}/secrets_store/stores

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores");
    client.get(&url).send().await?.json().await
}

pub async fn secrets_store_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores");
    client.post(&url).send().await?.json().await
}

