// API module for path: /accounts/{account_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn accounts_account_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}");
    client.get(&url).send().await?.json().await
}

pub async fn accounts_update_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_deletion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}");
    client.delete(&url).send().await?.json().await
}

