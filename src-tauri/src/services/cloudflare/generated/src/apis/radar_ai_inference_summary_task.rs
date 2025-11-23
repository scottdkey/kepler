// API module for path: /radar/ai/inference/summary/task

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ai_inference_summary_by_task(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ai/inference/summary/task");
    client.get(&url).send().await?.json().await
}

