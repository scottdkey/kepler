// API module for path: /radar/annotations/outages/locations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_annotations_outages_top(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/annotations/outages/locations");
    client.get(&url).send().await?.json().await
}

