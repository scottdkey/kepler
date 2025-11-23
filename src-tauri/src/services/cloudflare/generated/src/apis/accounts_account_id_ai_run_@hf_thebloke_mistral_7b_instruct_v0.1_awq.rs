// API module for path: /accounts/{account_id}/ai/run/@hf/thebloke/mistral-7b-instruct-v0.1-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_thebloke_mistral_7b_instruct_v0_1_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/thebloke/mistral-7b-instruct-v0.1-awq");
    client.post(&url).send().await?.json().await
}

