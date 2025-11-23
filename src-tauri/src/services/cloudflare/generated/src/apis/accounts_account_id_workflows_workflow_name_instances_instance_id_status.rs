// API module for path: /accounts/{account_id}/workflows/{workflow_name}/instances/{instance_id}/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_change_status_workflow_instance(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances/{instance_id}/status");
    client.patch(&url).send().await?.json().await
}

