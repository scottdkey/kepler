// API module for path: /accounts/{account_id}/ai/run/@hf/nousresearch/hermes-2-pro-mistral-7b

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_nousresearch_hermes_2_pro_mistral_7b(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/nousresearch/hermes-2-pro-mistral-7b");
    client.post(&url).send().await?.json().await
}

