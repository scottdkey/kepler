// API module for path: /zones/{zone_id}/secondary_dns/outgoing/disable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_primary_zone)_disable_outgoing_zone_transfers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing/disable");
    client.post(&url).send().await?.json().await
}

