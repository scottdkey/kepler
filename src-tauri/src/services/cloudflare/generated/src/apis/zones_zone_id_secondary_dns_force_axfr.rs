// API module for path: /zones/{zone_id}/secondary_dns/force_axfr

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn secondary_dns_(_secondary_zone)_force_axfr(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/secondary_dns/force_axfr");
    client.post(&url).send().await?.json().await
}

