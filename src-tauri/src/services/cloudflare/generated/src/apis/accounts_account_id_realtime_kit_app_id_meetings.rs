// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/meetings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_all_meetings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings");
    client.get(&url).send().await?.json().await
}

pub async fn create_meeting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/meetings");
    client.post(&url).send().await?.json().await
}

