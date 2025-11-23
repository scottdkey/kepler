// API module for path: /accounts/{account_id}/ai/run/@cf/huggingface/distilbert-sst-2-int8

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_huggingface_distilbert_sst_2_int8(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/huggingface/distilbert-sst-2-int8");
    client.post(&url).send().await?.json().await
}

