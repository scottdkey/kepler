// API module for path: /accounts/{account_id}/shares/{share_id}/resources

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn share_resources_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}/resources");
    client.get(&url).send().await?.json().await
}

pub async fn share_resource_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/shares/{share_id}/resources");
    client.post(&url).send().await?.json().await
}

