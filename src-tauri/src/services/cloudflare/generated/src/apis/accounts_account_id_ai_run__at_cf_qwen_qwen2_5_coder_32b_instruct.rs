// API module for path: /accounts/{account_id}/ai/run/@cf/qwen/qwen2.5-coder-32b-instruct

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_qwen_qwen2_5_coder_32b_instruct(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/qwen/qwen2.5-coder-32b-instruct");
    client.post(&url).send().await?.json().await
}

