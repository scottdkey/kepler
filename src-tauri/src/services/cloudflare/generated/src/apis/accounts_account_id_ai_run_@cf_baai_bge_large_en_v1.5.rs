// API module for path: /accounts/{account_id}/ai/run/@cf/baai/bge-large-en-v1.5

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_baai_bge_large_en_v1_5(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/baai/bge-large-en-v1.5");
    client.post(&url).send().await?.json().await
}

