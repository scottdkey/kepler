// API module for path: /accounts/{account_id}/access/custom_pages

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_custom_pages_list_custom_pages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/custom_pages");
    client.get(&url).send().await?.json().await
}

pub async fn access_custom_pages_create_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/custom_pages");
    client.post(&url).send().await?.json().await
}

