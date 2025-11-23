// API module for path: /zones/{zone_id}/dns_records/scan/trigger

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_records_for_a_zone_trigger_dns_scan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/scan/trigger");
    client.post(&url).send().await?.json().await
}

