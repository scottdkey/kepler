// API module for path: /users

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users");
    client.get(&url).send().await?.json().await
}

pub async fn UserCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users");
    client.post(&url).send().await?.json().await
}

