// API module for path: /accounts/{account_id}/ai/run/@cf/deepgram/nova-3-internal

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_websocket_run_cf_deepgram_nova_3_internal(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/deepgram/nova-3-internal");
    client.get(&url).send().await?.json().await
}

