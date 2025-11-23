// API module for path: /radar/http/timeseries_groups/http_protocol

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_timeseries_group_by_http_protocol(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/timeseries_groups/http_protocol");
    client.get(&url).send().await?.json().await
}

