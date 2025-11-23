// API module for path: /accounts/{account_id}/security-center/insights

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_security_center_insights(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/security-center/insights");
    client.get(&url).send().await?.json().await
}

