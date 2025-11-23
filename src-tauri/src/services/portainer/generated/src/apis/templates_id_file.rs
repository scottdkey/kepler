// API module for path: /templates/{id}/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TemplateFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/templates/{id}/file");
    client.post(&url).send().await?.json().await
}

