// API module for path: /radar/http/top/ases/os/{os}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_top_ases_by_operating_system(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/top/ases/os/{os}");
    client.get(&url).send().await?.json().await
}

