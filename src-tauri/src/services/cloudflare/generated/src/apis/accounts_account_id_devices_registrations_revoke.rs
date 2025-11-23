// API module for path: /accounts/{account_id}/devices/registrations/revoke

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn revoke_registrations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/registrations/revoke");
    client.post(&url).send().await?.json().await
}

