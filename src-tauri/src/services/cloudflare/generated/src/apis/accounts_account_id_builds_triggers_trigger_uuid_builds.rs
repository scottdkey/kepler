// API module for path: /accounts/{account_id}/builds/triggers/{trigger_uuid}/builds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn createManualBuild(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/builds/triggers/{trigger_uuid}/builds");
    client.post(&url).send().await?.json().await
}

