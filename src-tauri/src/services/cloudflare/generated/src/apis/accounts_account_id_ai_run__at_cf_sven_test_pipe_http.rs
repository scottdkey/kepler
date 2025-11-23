// API module for path: /accounts/{account_id}/ai/run/@cf/sven/test-pipe-http

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_websocket_run_cf_sven_test_pipe_http(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/sven/test-pipe-http");
    client.get(&url).send().await?.json().await
}

