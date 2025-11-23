// API module for path: /radar/entities/asns/{asn}/rel

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_asns_rel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/entities/asns/{asn}/rel");
    client.get(&url).send().await?.json().await
}

