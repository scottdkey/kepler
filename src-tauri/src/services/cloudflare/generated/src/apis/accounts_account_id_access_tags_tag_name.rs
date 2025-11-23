// API module for path: /accounts/{account_id}/access/tags/{tag_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_tags_get_a_tag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/tags/{tag_name}");
    client.get(&url).send().await?.json().await
}

pub async fn access_tags_update_a_tag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/tags/{tag_name}");
    client.put(&url).send().await?.json().await
}

pub async fn access_tags_delete_a_tag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/tags/{tag_name}");
    client.delete(&url).send().await?.json().await
}

