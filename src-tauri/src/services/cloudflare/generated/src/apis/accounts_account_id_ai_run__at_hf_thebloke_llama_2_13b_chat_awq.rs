// API module for path: /accounts/{account_id}/ai/run/@hf/thebloke/llama-2-13b-chat-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_thebloke_llama_2_13b_chat_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/thebloke/llama-2-13b-chat-awq");
    client.post(&url).send().await?.json().await
}

