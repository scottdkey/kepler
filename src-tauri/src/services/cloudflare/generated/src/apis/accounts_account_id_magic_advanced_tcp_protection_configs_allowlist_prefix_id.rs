// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist/{prefix_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAllowlistPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist/{prefix_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteAllowlistPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist/{prefix_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateAllowlistPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist/{prefix_id}");
    client.patch(&url).send().await?.json().await
}

