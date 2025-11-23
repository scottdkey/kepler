// API module for path: /radar/as112/timeseries_groups/dnssec

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_as112_timeseries_group_by_dnssec(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/as112/timeseries_groups/dnssec");
    client.get(&url).send().await?.json().await
}

