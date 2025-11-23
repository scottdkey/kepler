// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/livestreams/sessions/{livestream-session-id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_v2_livestreams_livestream_session_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/livestreams/sessions/{livestream-session-id}");
    client.get(&url).send().await?.json().await
}

