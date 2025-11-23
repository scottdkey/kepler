// API module for path: /accounts/{account_id}/alerting/v3/destinations/pagerduty/connect

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_destinations_with_pager_duty_connect_pager_duty(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/pagerduty/connect");
    client.post(&url).send().await?.json().await
}

