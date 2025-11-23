// API module for path: /accounts/{account_id}/cloudforce-one/scans/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_ConfigFetch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/scans/config");
    client.get(&url).send().await?.json().await
}

pub async fn post_ConfigCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/scans/config");
    client.post(&url).send().await?.json().await
}

