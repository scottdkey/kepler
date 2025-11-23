// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/summary

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetSessionSummary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/summary");
    client.get(&url).send().await?.json().await
}

pub async fn post_sessions_session_id_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/summary");
    client.post(&url).send().await?.json().await
}

