// API module for path: /accounts/{account_id}/workflows/{workflow_name}/instances/batch/terminate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_batch_terminate_workflow_instances(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances/batch/terminate");
    client.post(&url).send().await?.json().await
}

