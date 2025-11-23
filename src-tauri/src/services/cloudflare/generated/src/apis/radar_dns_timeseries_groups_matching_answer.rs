// API module for path: /radar/dns/timeseries_groups/matching_answer

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_timeseries_group_by_matching_answer_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/timeseries_groups/matching_answer");
    client.get(&url).send().await?.json().await
}

