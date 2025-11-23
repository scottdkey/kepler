// API module for path: /accounts/{account_id}/ai/run/@cf/thebloke/discolm-german-7b-v1-awq

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_thebloke_discolm_german_7b_v1_awq(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/thebloke/discolm-german-7b-v1-awq");
    client.post(&url).send().await?.json().await
}

