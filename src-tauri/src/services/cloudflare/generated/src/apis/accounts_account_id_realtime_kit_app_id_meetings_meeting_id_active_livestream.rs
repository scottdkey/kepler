// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/active-livestream

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_v2_meetings_meetingId_active_livestream(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/active-livestream");
    client.get(&url).send().await?.json().await
}

