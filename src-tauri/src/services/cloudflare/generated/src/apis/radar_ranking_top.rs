// API module for path: /radar/ranking/top

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ranking_top_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ranking/top");
    client.get(&url).send().await?.json().await
}

