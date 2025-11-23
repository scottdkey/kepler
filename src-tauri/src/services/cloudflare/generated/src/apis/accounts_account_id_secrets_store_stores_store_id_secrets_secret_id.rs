// API module for path: /accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_get_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}");
    client.get(&url).send().await?.json().await
}

pub async fn secrets_store_secret_delete_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn secrets_store_patch_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/{secret_id}");
    client.patch(&url).send().await?.json().await
}

