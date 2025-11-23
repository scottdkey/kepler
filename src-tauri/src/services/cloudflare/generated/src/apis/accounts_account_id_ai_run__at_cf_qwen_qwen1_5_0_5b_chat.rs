// API module for path: /accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-0.5b-chat

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_qwen_qwen1_5_0_5b_chat(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-0.5b-chat");
    client.post(&url).send().await?.json().await
}

