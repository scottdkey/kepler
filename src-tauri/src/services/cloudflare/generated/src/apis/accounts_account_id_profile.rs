// API module for path: /accounts/{account_id}/profile

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Accounts_getAccountProfile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/profile");
    client.get(&url).send().await?.json().await
}

pub async fn Accounts_modifyAccountProfile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/profile");
    client.put(&url).send().await?.json().await
}

