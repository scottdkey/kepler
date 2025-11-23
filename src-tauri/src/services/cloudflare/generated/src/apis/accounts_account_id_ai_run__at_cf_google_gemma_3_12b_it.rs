// API module for path: /accounts/{account_id}/ai/run/@cf/google/gemma-3-12b-it

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_google_gemma_3_12b_it(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/google/gemma-3-12b-it");
    client.post(&url).send().await?.json().await
}

