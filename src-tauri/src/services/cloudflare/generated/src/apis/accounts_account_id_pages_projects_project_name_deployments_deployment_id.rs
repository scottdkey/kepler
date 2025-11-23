// API module for path: /accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_deployment_get_deployment_info(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}");
    client.get(&url).send().await?.json().await
}

pub async fn pages_deployment_delete_deployment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}");
    client.delete(&url).send().await?.json().await
}

