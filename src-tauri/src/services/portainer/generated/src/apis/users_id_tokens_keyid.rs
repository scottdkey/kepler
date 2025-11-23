// API module for path: /users/{id}/tokens/{keyID}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserRemoveAPIKey(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}/tokens/{keyID}");
    client.delete(&url).send().await?.json().await
}

