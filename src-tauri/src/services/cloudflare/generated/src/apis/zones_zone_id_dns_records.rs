// API module for path: /zones/{zone_id}/dns_records

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_records_for_a_zone_list_dns_records(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records");
    client.get(&url).send().await?.json().await
}

pub async fn dns_records_for_a_zone_create_dns_record(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records");
    client.post(&url).send().await?.json().await
}

