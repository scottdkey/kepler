// API module for path: /radar/geolocations/{geo_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_geolocation_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/geolocations/{geo_id}");
    client.get(&url).send().await?.json().await
}

