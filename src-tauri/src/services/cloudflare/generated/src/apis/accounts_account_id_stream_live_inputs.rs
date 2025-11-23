// API module for path: /accounts/{account_id}/stream/live_inputs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_live_inputs_list_live_inputs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs");
    client.get(&url).send().await?.json().await
}

pub async fn stream_live_inputs_create_a_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs");
    client.post(&url).send().await?.json().await
}

