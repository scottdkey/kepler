// API module for path: /radar/netflows/timeseries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_netflows_timeseries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/netflows/timeseries");
    client.get(&url).send().await?.json().await
}

