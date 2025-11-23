// API module for path: /radar/ct/timeseries_groups/{dimension}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ct_timeseries_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ct/timeseries_groups/{dimension}");
    client.get(&url).send().await?.json().await
}

