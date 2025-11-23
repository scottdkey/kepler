// API module for path: /accounts/{account_id}/ai/run/@cf/meta/llama-guard-3-8b

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_meta_llama_guard_3_8b(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/meta/llama-guard-3-8b");
    client.post(&url).send().await?.json().await
}

