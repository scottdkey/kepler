// API module for path: /accounts/{account_id}/pages/projects/{project_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_project_get_project(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}");
    client.get(&url).send().await?.json().await
}

pub async fn pages_project_delete_project(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}");
    client.delete(&url).send().await?.json().await
}

pub async fn pages_project_update_project(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}");
    client.patch(&url).send().await?.json().await
}

