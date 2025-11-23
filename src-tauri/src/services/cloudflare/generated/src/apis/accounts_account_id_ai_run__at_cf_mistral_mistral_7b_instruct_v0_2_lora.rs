// API module for path: /accounts/{account_id}/ai/run/@cf/mistral/mistral-7b-instruct-v0.2-lora

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_mistral_mistral_7b_instruct_v0_2_lora(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/mistral/mistral-7b-instruct-v0.2-lora");
    client.post(&url).send().await?.json().await
}

