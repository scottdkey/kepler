// API module for path: /radar/ai/inference/summary/model

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ai_inference_summary_by_model(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ai/inference/summary/model");
    client.get(&url).send().await?.json().await
}

