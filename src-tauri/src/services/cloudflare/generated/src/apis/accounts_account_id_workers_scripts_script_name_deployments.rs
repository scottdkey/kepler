// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/deployments

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_deployments_list_deployments(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/deployments");
    client.get(&url).send().await?.json().await
}

pub async fn worker_deployments_create_deployment(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/deployments");
    client.post(&url).send().await?.json().await
}

