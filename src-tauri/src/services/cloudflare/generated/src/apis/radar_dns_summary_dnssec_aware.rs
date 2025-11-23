// API module for path: /radar/dns/summary/dnssec_aware

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_summary_by_dnssec_awareness(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/summary/dnssec_aware");
    client.get(&url).send().await?.json().await
}

