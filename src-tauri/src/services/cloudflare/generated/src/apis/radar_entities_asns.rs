// API module for path: /radar/entities/asns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_entities_asn_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/entities/asns");
    client.get(&url).send().await?.json().await
}

