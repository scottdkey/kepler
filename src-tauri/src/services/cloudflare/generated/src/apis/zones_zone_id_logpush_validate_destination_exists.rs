// API module for path: /zones/{zone_id}/logpush/validate/destination/exists

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_zones_zone_id_logpush_validate_destination_exists(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/validate/destination/exists");
    client.post(&url).send().await?.json().await
}

