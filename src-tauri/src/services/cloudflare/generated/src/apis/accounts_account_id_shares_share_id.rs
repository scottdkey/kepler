// API module for path: /accounts/{account_id}/shares/{share_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn shares_get_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}");
    client.get(&url).send().await?.json().await
}

pub async fn share_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}");
    client.put(&url).send().await?.json().await
}

pub async fn share_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}");
    client.delete(&url).send().await?.json().await
}

