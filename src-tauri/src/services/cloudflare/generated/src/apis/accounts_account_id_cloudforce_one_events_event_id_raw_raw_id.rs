// API module for path: /accounts/{account_id}/cloudforce-one/events/{event_id}/raw/{raw_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_EventRawRead(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}/raw/{raw_id}");
    client.get(&url).send().await?.json().await
}

pub async fn post_EventRawUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}/raw/{raw_id}");
    client.post(&url).send().await?.json().await
}

pub async fn patch_EventRawUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}/raw/{raw_id}");
    client.patch(&url).send().await?.json().await
}

