// API module for path: /users/{id}/tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserGetAPIKeys(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/tokens");
    client.get(&url).send().await?.json().await
}

pub async fn UserGenerateAPIKey(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/tokens");
    client.post(&url).send().await?.json().await
}

