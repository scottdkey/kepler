// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/livestream-sessions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_v2_livestreamsession_session_meetingId_active_livestream(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/livestream-sessions");
    client.get(&url).send().await?.json().await
}

