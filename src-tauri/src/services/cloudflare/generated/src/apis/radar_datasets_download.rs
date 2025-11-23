// API module for path: /radar/datasets/download

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_post_reports_dataset_download_url(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/datasets/download");
    client.post(&url).send().await?.json().await
}

