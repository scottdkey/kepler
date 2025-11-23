// API module for path: /zones/{zone_id}/dns_records/scan/review

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_records_for_a_zone_review_dns_scan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/scan/review");
    client.get(&url).send().await?.json().await
}

pub async fn dns_records_for_a_zone_apply_dns_scan_results(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/scan/review");
    client.post(&url).send().await?.json().await
}

