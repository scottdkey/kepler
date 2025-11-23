// API module for path: /radar/datasets/{alias}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_reports_dataset_download(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/datasets/{alias}");
    client.get(&url).send().await?.json().await
}

