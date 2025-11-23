// API module for path: /accounts/{account_id}/ai/run/@cf/tinyllama/tinyllama-1.1b-chat-v1.0

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_tinyllama_tinyllama_1_1b_chat_v1_0(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/tinyllama/tinyllama-1.1b-chat-v1.0");
    client.post(&url).send().await?.json().await
}

