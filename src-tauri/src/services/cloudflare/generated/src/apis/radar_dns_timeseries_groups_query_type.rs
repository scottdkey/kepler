// API module for path: /radar/dns/timeseries_groups/query_type

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_timeseries_group_by_query_type(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/timeseries_groups/query_type");
    client.get(&url).send().await?.json().await
}

