// API module for path: /accounts/{account_id}/secrets_store/stores/{store_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secrets_store_delete_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/secrets_store/stores/{store_id}");
    client.delete(&url).send().await?.json().await
}

