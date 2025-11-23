// API module for path: /templates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TemplateList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/templates");
    client.get(&url).send().await?.json().await
}

