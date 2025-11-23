// API module for path: /radar/http/summary/post_quantum

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_summary_by_post_quantum(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/summary/post_quantum");
    client.get(&url).send().await?.json().await
}

