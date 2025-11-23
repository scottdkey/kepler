// API module for path: /radar/dns/timeseries_groups/dnssec_e2e

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_timeseries_group_by_dnssec_e2e_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/timeseries_groups/dnssec_e2e");
    client.get(&url).send().await?.json().await
}

