// API module for path: /accounts/{account_id}/ai/run/@cf/openai/whisper-tiny-en

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_openai_whisper_tiny_en(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/openai/whisper-tiny-en");
    client.post(&url).send().await?.json().await
}

