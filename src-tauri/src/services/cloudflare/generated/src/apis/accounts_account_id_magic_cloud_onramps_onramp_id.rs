// API module for path: /accounts/{account_id}/magic/cloud/onramps/{onramp_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn onramps_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/{onramp_id}");
    client.get(&url).send().await?.json().await
}

pub async fn onramps_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/{onramp_id}");
    client.put(&url).send().await?.json().await
}

pub async fn onramps_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/{onramp_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn onramps_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/{onramp_id}");
    client.patch(&url).send().await?.json().await
}

