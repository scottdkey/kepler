// API module for path: /radar/entities/asns/{asn}/as_set

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_asns_as_set(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/entities/asns/{asn}/as_set");
    client.get(&url).send().await?.json().await
}

