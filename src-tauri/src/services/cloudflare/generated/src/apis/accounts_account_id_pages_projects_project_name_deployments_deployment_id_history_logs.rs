// API module for path: /accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/history/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pages_deployment_get_deployment_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/history/logs");
    client.get(&url).send().await?.json().await
}

