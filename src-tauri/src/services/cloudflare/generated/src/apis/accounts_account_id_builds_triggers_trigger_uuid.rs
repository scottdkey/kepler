// API module for path: /accounts/{account_id}/builds/triggers/{trigger_uuid}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn deleteTrigger(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateTrigger(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}");
    client.patch(&url).send().await?.json().await
}

