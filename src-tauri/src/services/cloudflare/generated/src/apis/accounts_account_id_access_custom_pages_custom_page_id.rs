// API module for path: /accounts/{account_id}/access/custom_pages/{custom_page_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_custom_pages_get_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/custom_pages/{custom_page_id}");
    client.get(&url).send().await?.json().await
}

pub async fn access_custom_pages_update_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/custom_pages/{custom_page_id}");
    client.put(&url).send().await?.json().await
}

pub async fn access_custom_pages_delete_a_custom_page(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/custom_pages/{custom_page_id}");
    client.delete(&url).send().await?.json().await
}

