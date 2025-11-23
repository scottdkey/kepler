// API module for path: /accounts/{account_id}/ai/run/@cf/meta/llama-3.1-70b-instruct-preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_meta_llama_3_1_70b_instruct_preview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/meta/llama-3.1-70b-instruct-preview");
    client.post(&url).send().await?.json().await
}

