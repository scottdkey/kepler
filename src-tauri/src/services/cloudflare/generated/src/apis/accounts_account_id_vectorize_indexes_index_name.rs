// API module for path: /accounts/{account_id}/vectorize/indexes/{index_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_(_deprecated)_get_vectorize_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes/{index_name}");
    client.get(&url).send().await?.json().await
}

pub async fn vectorize_(_deprecated)_update_vectorize_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes/{index_name}");
    client.put(&url).send().await?.json().await
}

pub async fn vectorize_(_deprecated)_delete_vectorize_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes/{index_name}");
    client.delete(&url).send().await?.json().await
}

