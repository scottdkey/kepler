// API module for path: /accounts/{account_id}/ai/run/@cf/ai4bharat/indictrans2-en-indic-1B

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_ai4bharat_indictrans2_en_indic_1B(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/ai4bharat/indictrans2-en-indic-1B");
    client.post(&url).send().await?.json().await
}

