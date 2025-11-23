// API module for path: /accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-1.8b-chat

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_qwen_qwen1_5_1_8b_chat(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/qwen/qwen1.5-1.8b-chat");
    client.post(&url).send().await?.json().await
}

