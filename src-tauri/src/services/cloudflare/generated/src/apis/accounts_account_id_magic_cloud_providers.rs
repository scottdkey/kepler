// API module for path: /accounts/{account_id}/magic/cloud/providers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn providers_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers");
    client.get(&url).send().await?.json().await
}

pub async fn providers_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/providers");
    client.post(&url).send().await?.json().await
}

