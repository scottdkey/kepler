// API module for path: /users/me

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CurrentUserInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/me");
    client.get(&url).send().await?.json().await
}

