// API module for path: /accounts/{account_id}/ai/run/@cf/microsoft/phi-2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_microsoft_phi_2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/microsoft/phi-2");
    client.post(&url).send().await?.json().await
}

