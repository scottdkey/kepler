// API module for path: /accounts/{account_id}/ai/run/@cf/baai/bge-m3

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_baai_bge_m3(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/baai/bge-m3");
    client.post(&url).send().await?.json().await
}

