// API module for path: /accounts/{account_id}/ai/run/@cf/pipecat-ai/smart-turn-v2

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_websocket_run_cf_pipecat_ai_smart_turn_v2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/pipecat-ai/smart-turn-v2");
    client.get(&url).send().await?.json().await
}

