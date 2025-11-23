// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/{prefix_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/{prefix_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deletePrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/{prefix_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updatePrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes/{prefix_id}");
    client.patch(&url).send().await?.json().await
}

