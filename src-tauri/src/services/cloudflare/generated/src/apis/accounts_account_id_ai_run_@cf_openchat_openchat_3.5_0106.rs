// API module for path: /accounts/{account_id}/ai/run/@cf/openchat/openchat-3.5-0106

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_openchat_openchat_3_5_0106(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/openchat/openchat-3.5-0106");
    client.post(&url).send().await?.json().await
}

