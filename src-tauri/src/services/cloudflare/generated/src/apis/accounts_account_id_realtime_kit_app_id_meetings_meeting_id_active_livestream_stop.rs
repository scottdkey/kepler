// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/active-livestream/stop

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stop_livestreaming(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/active-livestream/stop");
    client.post(&url).send().await?.json().await
}

