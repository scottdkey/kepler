// API module for path: /accounts/{account_id}/ai/run/@hf/thebloke/openhermes-2.5-mistral-7b-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_thebloke_openhermes_2_5_mistral_7b_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/thebloke/openhermes-2.5-mistral-7b-awq");
    client.post(&url).send().await?.json().await
}

