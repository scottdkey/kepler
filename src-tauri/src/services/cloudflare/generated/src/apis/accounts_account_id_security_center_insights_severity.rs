// API module for path: /accounts/{account_id}/security-center/insights/severity

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_security_center_insight_counts_by_severity(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/security-center/insights/severity");
    client.get(&url).send().await?.json().await
}

