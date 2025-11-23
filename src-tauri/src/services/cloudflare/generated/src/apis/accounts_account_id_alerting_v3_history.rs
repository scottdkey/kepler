// API module for path: /accounts/{account_id}/alerting/v3/history

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_history_list_history(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/history");
    client.get(&url).send().await?.json().await
}

