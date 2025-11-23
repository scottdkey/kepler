// API module for path: /radar/entities/locations/{location}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_entities_location_by_alpha2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/entities/locations/{location}");
    client.get(&url).send().await?.json().await
}

