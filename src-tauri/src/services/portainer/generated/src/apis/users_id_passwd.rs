// API module for path: /users/{id}/passwd

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserUpdatePassword(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/passwd");
    client.put(&url).send().await?.json().await
}

