// API module for path: /radar/datasets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_reports_datasets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/datasets");
    client.get(&url).send().await?.json().await
}

