// API module for path: /accounts/{account_id}/access/tags

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_tags_list_tags(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/tags");
    client.get(&url).send().await?.json().await
}

pub async fn access_tags_create_tag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/tags");
    client.post(&url).send().await?.json().await
}

