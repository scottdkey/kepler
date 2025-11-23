// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/validate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_prefixes_validate_prefix(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/validate");
    client.post(&url).send().await?.json().await
}

