// API module for path: /accounts/{account_id}/workflows/{workflow_name}/instances/terminate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_status_terminate_workflow_instances(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances/terminate");
    client.get(&url).send().await?.json().await
}

