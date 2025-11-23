// API module for path: /accounts/{account_id}/vectorize/v2/indexes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_list_vectorize_indexes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes");
    client.get(&url).send().await?.json().await
}

pub async fn vectorize_create_vectorize_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes");
    client.post(&url).send().await?.json().await
}

