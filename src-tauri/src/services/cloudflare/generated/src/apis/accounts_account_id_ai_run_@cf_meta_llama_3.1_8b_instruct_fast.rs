// API module for path: /accounts/{account_id}/ai/run/@cf/meta/llama-3.1-8b-instruct-fast

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_meta_llama_3_1_8b_instruct_fast(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/meta/llama-3.1-8b-instruct-fast");
    client.post(&url).send().await?.json().await
}

