// API module for path: /radar/ranking/internet_services/top

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ranking_top_internet_services(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ranking/internet_services/top");
    client.get(&url).send().await?.json().await
}

