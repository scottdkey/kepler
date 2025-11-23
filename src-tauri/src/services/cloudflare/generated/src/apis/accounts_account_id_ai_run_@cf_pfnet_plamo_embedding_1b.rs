// API module for path: /accounts/{account_id}/ai/run/@cf/pfnet/plamo-embedding-1b

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_pfnet_plamo_embedding_1b(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/pfnet/plamo-embedding-1b");
    client.post(&url).send().await?.json().await
}

