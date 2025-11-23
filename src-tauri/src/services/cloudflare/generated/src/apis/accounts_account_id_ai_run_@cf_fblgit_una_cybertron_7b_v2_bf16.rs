// API module for path: /accounts/{account_id}/ai/run/@cf/fblgit/una-cybertron-7b-v2-bf16

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_fblgit_una_cybertron_7b_v2_bf16(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/fblgit/una-cybertron-7b-v2-bf16");
    client.post(&url).send().await?.json().await
}

