// API module for path: /custom_templates/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn CustomTemplateUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn CustomTemplateDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/{id}");
    client.delete(&url).send().await?.json().await
}

