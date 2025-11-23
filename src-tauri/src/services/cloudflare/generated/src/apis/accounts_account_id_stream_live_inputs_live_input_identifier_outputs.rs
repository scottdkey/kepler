// API module for path: /accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_live_inputs_list_all_outputs_associated_with_a_specified_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs");
    client.get(&url).send().await?.json().await
}

pub async fn stream_live_inputs_create_a_new_output,_connected_to_a_live_input(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/live_inputs/{live_input_identifier}/outputs");
    client.post(&url).send().await?.json().await
}

