// API module for path: /accounts/{account_id}/workflows/{workflow_name}/instances/{instance_id}/events/{event_type}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn wor_send_event_workflow_instance(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workflows/{workflow_name}/instances/{instance_id}/events/{event_type}");
    client.post(&url).send().await?.json().await
}

