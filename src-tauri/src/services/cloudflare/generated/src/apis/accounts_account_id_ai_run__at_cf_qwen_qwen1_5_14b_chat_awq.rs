// API module for path: /accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-14b-chat-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_qwen_qwen1_5_14b_chat_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-14b-chat-awq");
    client.post(&url).send().await?.json().await
}

