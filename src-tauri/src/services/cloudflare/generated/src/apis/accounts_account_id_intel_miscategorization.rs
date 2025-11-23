// API module for path: /accounts/{account_id}/intel/miscategorization

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn miscategorization_create_miscategorization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/miscategorization");
    client.post(&url).send().await?.json().await
}

