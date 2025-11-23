// API module for path: /users/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UserInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn UserUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn UserDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/users/{id}");
    client.delete(&url).send().await?.json().await
}

