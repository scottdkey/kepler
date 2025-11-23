// API module for path: /accounts/{account_id}/load_balancers/monitors/{monitor_id}/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitors_preview_monitor(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}/preview");
    client.post(&url).send().await?.json().await
}

