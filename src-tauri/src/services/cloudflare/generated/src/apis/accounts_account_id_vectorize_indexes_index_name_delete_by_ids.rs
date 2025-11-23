// API module for path: /accounts/{account_id}/vectorize/indexes/{index_name}/delete-by-ids

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_(_deprecated)_delete_vectors_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/indexes/{index_name}/delete-by-ids");
    client.post(&url).send().await?.json().await
}

