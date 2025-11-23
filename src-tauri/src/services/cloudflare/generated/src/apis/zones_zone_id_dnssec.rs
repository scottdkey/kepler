// API module for path: /zones/{zone_id}/dnssec

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dnssec_dnssec_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dnssec");
    client.get(&url).send().await?.json().await
}

pub async fn dnssec_delete_dnssec_records(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dnssec");
    client.delete(&url).send().await?.json().await
}

pub async fn dnssec_edit_dnssec_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dnssec");
    client.patch(&url).send().await?.json().await
}

