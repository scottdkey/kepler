// API module for path: /accounts/{account_id}/intel/ip

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_intelligence_get_ip_overview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/ip");
    client.get(&url).send().await?.json().await
}

