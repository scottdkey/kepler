// API module for path: /accounts/{account_id}/cloudforce-one/events/datasets/populate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_DatasetPopulate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/datasets/populate");
    client.post(&url).send().await?.json().await
}

