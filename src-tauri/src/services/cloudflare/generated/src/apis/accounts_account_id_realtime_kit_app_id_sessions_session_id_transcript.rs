// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/transcript

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetSessionTranscript(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/transcript");
    client.get(&url).send().await?.json().await
}

