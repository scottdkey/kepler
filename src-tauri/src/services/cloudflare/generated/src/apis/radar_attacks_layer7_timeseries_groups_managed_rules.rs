// API module for path: /radar/attacks/layer7/timeseries_groups/managed_rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer7_timeseries_group_by_managed_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer7/timeseries_groups/managed_rules");
    client.get(&url).send().await?.json().await
}

