// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/participants

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_meeting_participants(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/participants");
    client.get(&url).send().await?.json().await
}

pub async fn add_participant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/participants");
    client.post(&url).send().await?.json().await
}

