// API module for path: /accounts/{account_id}/secrets_store/stores/{store_id}/secrets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_secrets_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets");
    client.get(&url).send().await?.json().await
}

pub async fn secrets_store_secret_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets");
    client.post(&url).send().await?.json().await
}

pub async fn secrets_store_delete_bulk(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets");
    client.delete(&url).send().await?.json().await
}

