// API module for path: /accounts/{account_id}/devices/revoke

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_revoke_devices(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/revoke");
    client.post(&url).send().await?.json().await
}

