// API module for path: /custom_templates/{id}/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/{id}/file");
    client.get(&url).send().await?.json().await
}

