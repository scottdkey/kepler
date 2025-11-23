// API module for path: /accounts/{account_id}/abuse-reports

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ListAbuseReports(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/abuse-reports");
    client.get(&url).send().await?.json().await
}

