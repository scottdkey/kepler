// API module for path: /zones/{zone_id}/secondary_dns/outgoing

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_primary_zone)_primary_zone_configuration_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing");
    client.get(&url).send().await?.json().await
}

pub async fn secondary_dns_(_primary_zone)_create_primary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing");
    client.post(&url).send().await?.json().await
}

pub async fn secondary_dns_(_primary_zone)_update_primary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing");
    client.put(&url).send().await?.json().await
}

pub async fn secondary_dns_(_primary_zone)_delete_primary_zone_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing");
    client.delete(&url).send().await?.json().await
}

