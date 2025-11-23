// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listAllowlistPrefixesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist");
    client.get(&url).send().await?.json().await
}

pub async fn createAllowlistedPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist");
    client.post(&url).send().await?.json().await
}

pub async fn deleteAllowlistPrefixesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/allowlist");
    client.delete(&url).send().await?.json().await
}

