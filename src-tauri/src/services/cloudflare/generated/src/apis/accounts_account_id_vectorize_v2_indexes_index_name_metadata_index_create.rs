// API module for path: /accounts/{account_id}/vectorize/v2/indexes/{index_name}/metadata_index/create

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_create_metadata_index(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes/{index_name}/metadata_index/create");
    client.post(&url).send().await?.json().await
}

