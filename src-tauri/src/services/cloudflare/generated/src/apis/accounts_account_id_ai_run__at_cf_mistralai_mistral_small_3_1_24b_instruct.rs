// API module for path: /accounts/{account_id}/ai/run/@cf/mistralai/mistral-small-3.1-24b-instruct

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_mistralai_mistral_small_3_1_24b_instruct(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/mistralai/mistral-small-3.1-24b-instruct");
    client.post(&url).send().await?.json().await
}

