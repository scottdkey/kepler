// API module for path: /accounts/{account_id}/alerting/v3/available_alerts

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_alert_types_get_alert_types(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/available_alerts");
    client.get(&url).send().await?.json().await
}

