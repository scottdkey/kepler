// API module for path: /accounts/{account_id}/cloudforce-one/events/{event_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_EventReadDeprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}");
    client.get(&url).send().await?.json().await
}

pub async fn post_EventUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}");
    client.post(&url).send().await?.json().await
}

pub async fn delete_EventDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn patch_EventUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/{event_id}");
    client.patch(&url).send().await?.json().await
}

