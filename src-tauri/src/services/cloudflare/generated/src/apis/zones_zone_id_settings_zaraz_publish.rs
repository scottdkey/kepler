// API module for path: /zones/{zone_id}/settings/zaraz/publish

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_zones_zone_identifier_zaraz_publish(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/zaraz/publish");
    client.post(&url).send().await?.json().await
}

