// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_meeting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}");
    client.get(&url).send().await?.json().await
}

pub async fn replace_meeting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}");
    client.put(&url).send().await?.json().await
}

pub async fn update_meeting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}");
    client.patch(&url).send().await?.json().await
}

