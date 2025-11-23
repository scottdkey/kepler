// API module for path: /accounts/{account_id}/stream/live_inputs/{live_input_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_live_inputs_retrieve_a_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn stream_live_inputs_update_a_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn stream_live_inputs_delete_a_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}");
    client.delete(&url).send().await?.json().await
}

