// API module for path: /accounts/{account_id}/ai/run/@cf/ibm-granite/granite-4.0-h-micro

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_ibm_granite_granite_4_0_h_micro(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/ibm-granite/granite-4.0-h-micro");
    client.post(&url).send().await?.json().await
}

