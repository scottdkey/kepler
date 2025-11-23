// API module for path: /accounts/{account_id}/vectorize/indexes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_(_deprecated)_list_vectorize_indexes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes");
    client.get(&url).send().await?.json().await
}

pub async fn vectorize_(_deprecated)_create_vectorize_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes");
    client.post(&url).send().await?.json().await
}

