// API module for path: /radar/email/routing/timeseries_groups/encrypted

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_email_routing_timeseries_group_by_encrypted(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/email/routing/timeseries_groups/encrypted");
    client.get(&url).send().await?.json().await
}

