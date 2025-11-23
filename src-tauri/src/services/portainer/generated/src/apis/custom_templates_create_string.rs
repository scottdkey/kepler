// API module for path: /custom_templates/create/string

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateCreateString(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/create/string");
    client.post(&url).send().await?.json().await
}

