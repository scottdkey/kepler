// API module for path: /zones/{zone_id}/dns_records/batch

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_records_for_a_zone_batch_dns_records(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/batch");
    client.post(&url).send().await?.json().await
}

