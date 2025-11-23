// API module for path: /accounts/{account_id}/ai/run/@cf/meta/llama-2-7b-chat-fp16

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_meta_llama_2_7b_chat_fp16(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/meta/llama-2-7b-chat-fp16");
    client.post(&url).send().await?.json().await
}

