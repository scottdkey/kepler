// API module for path: /kubernetes/{id}/roles/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteRoles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/roles/delete");
    client.post(&url).send().await?.json().await
}

