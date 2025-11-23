// API module for path: /custom_templates/create/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateCreateFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/create/file");
    client.post(&url).send().await?.json().await
}

