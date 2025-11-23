// API module for path: /radar/dns/summary/response_code

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_summary_by_response_code(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/summary/response_code");
    client.get(&url).send().await?.json().await
}

