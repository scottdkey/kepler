// API module for path: /radar/ranking/internet_services/timeseries_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ranking_internet_services_timeseries(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ranking/internet_services/timeseries_groups");
    client.get(&url).send().await?.json().await
}

