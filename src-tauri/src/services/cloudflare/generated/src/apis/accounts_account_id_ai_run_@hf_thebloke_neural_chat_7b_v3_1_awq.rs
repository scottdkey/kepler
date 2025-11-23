// API module for path: /accounts/{account_id}/ai/run/@hf/thebloke/neural-chat-7b-v3-1-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_thebloke_neural_chat_7b_v3_1_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/thebloke/neural-chat-7b-v3-1-awq");
    client.post(&url).send().await?.json().await
}

