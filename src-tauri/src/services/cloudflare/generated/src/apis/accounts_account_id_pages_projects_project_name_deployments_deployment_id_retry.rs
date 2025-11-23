// API module for path: /accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/retry

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_deployment_retry_deployment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/retry");
    client.post(&url).send().await?.json().await
}

