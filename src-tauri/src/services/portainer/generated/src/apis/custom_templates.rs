// API module for path: /custom_templates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates");
    client.get(&url).send().await?.json().await
}

