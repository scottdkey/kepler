// API module for path: /custom_templates/{id}/git_fetch

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn CustomTemplateGitFetch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/custom_templates/{id}/git_fetch");
    client.put(&url).send().await?.json().await
}

