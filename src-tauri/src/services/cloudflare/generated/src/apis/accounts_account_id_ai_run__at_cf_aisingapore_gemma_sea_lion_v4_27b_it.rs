// API module for path: /accounts/{account_id}/ai/run/@cf/aisingapore/gemma-sea-lion-v4-27b-it

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_aisingapore_gemma_sea_lion_v4_27b_it(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/aisingapore/gemma-sea-lion-v4-27b-it");
    client.post(&url).send().await?.json().await
}

