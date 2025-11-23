// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_protection_status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getProtectionStatus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_protection_status");
    client.get(&url).send().await?.json().await
}

pub async fn updateProtectionStatus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/tcp_protection_status");
    client.patch(&url).send().await?.json().await
}

