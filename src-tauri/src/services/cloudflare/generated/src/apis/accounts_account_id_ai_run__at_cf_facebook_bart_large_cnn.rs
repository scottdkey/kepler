// API module for path: /accounts/{account_id}/ai/run/@cf/facebook/bart-large-cnn

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_facebook_bart_large_cnn(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/facebook/bart-large-cnn");
    client.post(&url).send().await?.json().await
}

