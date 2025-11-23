// API module for path: /accounts/{account_id}/ai/run/@hf/meta-llama/meta-llama-3-8b-instruct

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_meta_llama_meta_llama_3_8b_instruct(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/meta-llama/meta-llama-3-8b-instruct");
    client.post(&url).send().await?.json().await
}

