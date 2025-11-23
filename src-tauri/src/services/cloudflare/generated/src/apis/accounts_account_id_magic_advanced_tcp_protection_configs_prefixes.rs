// API module for path: /accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listPrefixesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes");
    client.get(&url).send().await?.json().await
}

pub async fn createPrefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes");
    client.post(&url).send().await?.json().await
}

pub async fn deletePrefixesForAccount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/advanced_tcp_protection/configs/prefixes");
    client.delete(&url).send().await?.json().await
}

