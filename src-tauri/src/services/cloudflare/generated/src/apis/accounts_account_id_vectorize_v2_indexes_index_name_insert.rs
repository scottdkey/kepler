// API module for path: /accounts/{account_id}/vectorize/v2/indexes/{index_name}/insert

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_insert_vector(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes/{index_name}/insert");
    client.post(&url).send().await?.json().await
}

