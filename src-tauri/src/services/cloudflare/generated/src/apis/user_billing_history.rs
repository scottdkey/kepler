// API module for path: /user/billing/history

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_billing_history_(_deprecated)_billing_history_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/billing/history");
    client.get(&url).send().await?.json().await
}

