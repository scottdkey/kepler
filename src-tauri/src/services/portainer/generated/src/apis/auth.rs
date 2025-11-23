// API module for path: /auth

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn AuthenticateUser(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/auth");
    client.post(&url).send().await?.json().await
}

