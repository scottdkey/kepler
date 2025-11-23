// API module for path: /accounts/{account_id}/devices/registrations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_registrations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/registrations");
    client.get(&url).send().await?.json().await
}

pub async fn delete_registrations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/registrations");
    client.delete(&url).send().await?.json().await
}

