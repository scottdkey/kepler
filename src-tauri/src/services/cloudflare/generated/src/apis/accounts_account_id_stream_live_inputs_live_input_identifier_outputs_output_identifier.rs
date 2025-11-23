// API module for path: /accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs/{output_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_live_inputs_update_an_output(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs/{output_identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn stream_live_inputs_delete_an_output(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs/{output_identifier}");
    client.delete(&url).send().await?.json().await
}

