// API module for path: /radar/as112/timeseries_groups/edns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_as112_timeseries_group_by_edns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/as112/timeseries_groups/edns");
    client.get(&url).send().await?.json().await
}

