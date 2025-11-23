// API module for path: /accounts/{account_id}/alerting/v3/destinations/eligible

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_mechanism_eligibility_get_delivery_mechanism_eligibility(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/eligible");
    client.get(&url).send().await?.json().await
}

