// API module for path: /zones/{zone_id}/secondary_dns/outgoing/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_primary_zone)_get_outgoing_zone_transfer_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/outgoing/status");
    client.get(&url).send().await?.json().await
}

