// API module for path: /accounts/{account_id}/ai/run/@cf/google/gemma-2b-it-lora

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_google_gemma_2b_it_lora(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/google/gemma-2b-it-lora");
    client.post(&url).send().await?.json().await
}

