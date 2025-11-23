// API module for path: /radar/entities/asns/{asn}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_entities_asn_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/entities/asns/{asn}");
    client.get(&url).send().await?.json().await
}

