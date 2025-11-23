// API module for path: /radar/netflows/top/ases

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_netflows_top_ases(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/netflows/top/ases");
    client.get(&url).send().await?.json().await
}

