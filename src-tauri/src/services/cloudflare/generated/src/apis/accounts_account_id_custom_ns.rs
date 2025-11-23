// API module for path: /accounts/{account_id}/custom_ns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_level_custom_nameservers_list_account_custom_nameservers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/custom_ns");
    client.get(&url).send().await?.json().await
}

pub async fn account_level_custom_nameservers_add_account_custom_nameserver(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/custom_ns");
    client.post(&url).send().await?.json().await
}

