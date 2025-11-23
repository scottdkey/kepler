// API module for path: /accounts/{account_id}/ai/run/@cf/deepgram/aura-2-en

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_websocket_run_cf_deepgram_aura_2_en(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepgram/aura-2-en");
    client.get(&url).send().await?.json().await
}

pub async fn workers_ai_post_run_cf_deepgram_aura_2_en(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepgram/aura-2-en");
    client.post(&url).send().await?.json().await
}

