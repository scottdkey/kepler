// API module for path: /accounts/{account_id}/ai/run/@hf/nexusflow/starling-lm-7b-beta

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_hf_nexusflow_starling_lm_7b_beta(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@hf/nexusflow/starling-lm-7b-beta");
    client.post(&url).send().await?.json().await
}

