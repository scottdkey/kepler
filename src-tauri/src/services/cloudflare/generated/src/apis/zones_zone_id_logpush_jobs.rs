// API module for path: /zones/{zone_id}/logpush/jobs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zones_zone_id_logpush_jobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/jobs");
    client.get(&url).send().await?.json().await
}

pub async fn post_zones_zone_id_logpush_jobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/jobs");
    client.post(&url).send().await?.json().await
}

