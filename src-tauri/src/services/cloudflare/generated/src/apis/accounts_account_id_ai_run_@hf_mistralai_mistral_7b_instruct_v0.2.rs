// API module for path: /accounts/{account_id}/ai/run/@hf/mistralai/mistral-7b-instruct-v0.2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_mistralai_mistral_7b_instruct_v0_2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/mistralai/mistral-7b-instruct-v0.2");
    client.post(&url).send().await?.json().await
}

