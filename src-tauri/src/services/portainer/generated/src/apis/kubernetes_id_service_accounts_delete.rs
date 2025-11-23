// API module for path: /kubernetes/{id}/service_accounts/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteServiceAccounts(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/service_accounts/delete");
    client.post(&url).send().await?.json().await
}

