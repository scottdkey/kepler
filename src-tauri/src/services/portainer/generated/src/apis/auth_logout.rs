// API module for path: /auth/logout

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Logout(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/auth/logout");
    client.post(&url).send().await?.json().await
}

