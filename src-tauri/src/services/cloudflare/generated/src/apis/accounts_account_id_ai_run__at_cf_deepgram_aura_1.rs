// API module for path: /accounts/{account_id}/ai/run/@cf/deepgram/aura-1

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_websocket_run_cf_deepgram_aura_1(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepgram/aura-1");
    client.get(&url).send().await?.json().await
}

pub async fn workers_ai_post_run_cf_deepgram_aura_1(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepgram/aura-1");
    client.post(&url).send().await?.json().await
}

