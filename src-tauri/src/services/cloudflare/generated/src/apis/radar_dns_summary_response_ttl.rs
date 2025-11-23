// API module for path: /radar/dns/summary/response_ttl

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_summary_by_response_ttl(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/summary/response_ttl");
    client.get(&url).send().await?.json().await
}

