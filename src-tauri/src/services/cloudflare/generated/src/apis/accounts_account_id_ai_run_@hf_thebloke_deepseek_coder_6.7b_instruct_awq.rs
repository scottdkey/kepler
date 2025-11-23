// API module for path: /accounts/{account_id}/ai/run/@hf/thebloke/deepseek-coder-6.7b-instruct-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_thebloke_deepseek_coder_6_7b_instruct_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/thebloke/deepseek-coder-6.7b-instruct-awq");
    client.post(&url).send().await?.json().await
}

