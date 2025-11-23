// API module for path: /accounts/{account_id}/devices/registrations/unrevoke

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn unrevoke_registrations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/registrations/unrevoke");
    client.post(&url).send().await?.json().await
}

