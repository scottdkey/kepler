// API module for path: /accounts/{account_identifier}/custom_pages/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_pages_for_an_account_get_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_identifier}/custom_pages/{identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_pages_for_an_account_update_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_identifier}/custom_pages/{identifier}");
    client.put(&url).send().await?.json().await
}

