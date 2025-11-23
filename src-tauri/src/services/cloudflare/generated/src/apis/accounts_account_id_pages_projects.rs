// API module for path: /accounts/{account_id}/pages/projects

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_project_get_projects(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects");
    client.get(&url).send().await?.json().await
}

pub async fn pages_project_create_project(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects");
    client.post(&url).send().await?.json().await
}

