// API module for path: /radar/dns/summary/dnssec

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_summary_by_dnssec(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/summary/dnssec");
    client.get(&url).send().await?.json().await
}

