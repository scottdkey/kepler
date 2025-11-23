// API module for path: /zones/{zone_id}/dns_records/{dns_record_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_records_for_a_zone_dns_record_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/{dns_record_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dns_records_for_a_zone_update_dns_record(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/{dns_record_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dns_records_for_a_zone_delete_dns_record(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/{dns_record_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn dns_records_for_a_zone_patch_dns_record(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_records/{dns_record_id}");
    client.patch(&url).send().await?.json().await
}

