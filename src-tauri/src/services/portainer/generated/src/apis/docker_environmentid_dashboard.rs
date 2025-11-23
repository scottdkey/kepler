// API module for path: /docker/{environmentId}/dashboard

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dockerDashboard(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/docker/{environmentId}/dashboard");
    client.get(&url).send().await?.json().await
}

