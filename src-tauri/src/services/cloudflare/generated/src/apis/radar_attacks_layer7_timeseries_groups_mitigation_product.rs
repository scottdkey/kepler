// API module for path: /radar/attacks/layer7/timeseries_groups/mitigation_product

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer7_timeseries_group_by_mitigation_product(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer7/timeseries_groups/mitigation_product");
    client.get(&url).send().await?.json().await
}

