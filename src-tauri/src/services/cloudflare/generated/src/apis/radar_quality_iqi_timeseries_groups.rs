// API module for path: /radar/quality/iqi/timeseries_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_quality_index_timeseries_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/quality/iqi/timeseries_groups");
    client.get(&url).send().await?.json().await
}

