// API module for path: /radar/dns/timeseries_groups/dnssec_aware

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_dns_timeseries_group_by_dnssec_awareness(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/dns/timeseries_groups/dnssec_aware");
    client.get(&url).send().await?.json().await
}

