// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/recordings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_all_recordings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/recordings");
    client.get(&url).send().await?.json().await
}

pub async fn start_recording(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/recordings");
    client.post(&url).send().await?.json().await
}

