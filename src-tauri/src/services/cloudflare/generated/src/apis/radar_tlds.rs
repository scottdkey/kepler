// API module for path: /radar/tlds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_tlds(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/tlds");
    client.get(&url).send().await?.json().await
}

