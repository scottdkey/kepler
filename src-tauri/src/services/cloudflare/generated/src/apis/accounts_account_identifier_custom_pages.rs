// API module for path: /accounts/{account_identifier}/custom_pages

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_pages_for_an_account_list_custom_pages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_identifier}/custom_pages");
    client.get(&url).send().await?.json().await
}

