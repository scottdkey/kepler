// API module for path: /resource_controls/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ResourceControlUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/resource_controls/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn ResourceControlDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/resource_controls/{id}");
    client.delete(&url).send().await?.json().await
}

