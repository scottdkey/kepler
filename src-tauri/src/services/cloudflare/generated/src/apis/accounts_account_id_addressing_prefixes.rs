// API module for path: /accounts/{account_id}/addressing/prefixes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefixes_list_prefixes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_prefixes_add_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes");
    client.post(&url).send().await?.json().await
}

