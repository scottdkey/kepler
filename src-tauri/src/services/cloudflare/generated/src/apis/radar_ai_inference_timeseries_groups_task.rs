// API module for path: /radar/ai/inference/timeseries_groups/task

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ai_inference_timeseries_group_by_task(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ai/inference/timeseries_groups/task");
    client.get(&url).send().await?.json().await
}

