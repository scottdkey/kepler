// API module for path: /accounts/{account_id}/alerting/v3/destinations/pagerduty

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_destinations_with_pager_duty_list_pager_duty_services(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/pagerduty");
    client.get(&url).send().await?.json().await
}

pub async fn notification_destinations_with_pager_duty_delete_pager_duty_services(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/pagerduty");
    client.delete(&url).send().await?.json().await
}

