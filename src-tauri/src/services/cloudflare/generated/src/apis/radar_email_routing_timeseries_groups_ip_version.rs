// API module for path: /radar/email/routing/timeseries_groups/ip_version

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_routing_timeseries_group_by_ip_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/routing/timeseries_groups/ip_version");
    client.get(&url).send().await?.json().await
}

