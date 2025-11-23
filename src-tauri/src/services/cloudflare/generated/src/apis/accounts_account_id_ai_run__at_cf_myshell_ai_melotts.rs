// API module for path: /accounts/{account_id}/ai/run/@cf/myshell-ai/melotts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_myshell_ai_melotts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/myshell-ai/melotts");
    client.post(&url).send().await?.json().await
}

