// API module for path: /accounts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn accounts_list_accounts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts");
    client.get(&url).send().await?.json().await
}

pub async fn account_creation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts");
    client.post(&url).send().await?.json().await
}

