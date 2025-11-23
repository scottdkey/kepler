// API module for path: /zones/{zone_id}/secondary_dns/incoming

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_secondary_zone)_secondary_zone_configuration_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/incoming");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_secondary_zone)_create_secondary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/incoming");
    client.post(&url).send().await?.json().await
}

pub async fn secondary_dns_(_secondary_zone)_update_secondary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/incoming");
    client.put(&url).send().await?.json().await
}

pub async fn secondary_dns_(_secondary_zone)_delete_secondary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/incoming");
    client.delete(&url).send().await?.json().await
}

