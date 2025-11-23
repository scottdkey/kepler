// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/participants/{participant_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetParticipantDetails(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/sessions/{session_id}/participants/{participant_id}");
    client.get(&url).send().await?.json().await
}

