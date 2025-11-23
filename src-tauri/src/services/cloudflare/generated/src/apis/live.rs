// API module for path: /live

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_live(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/live");
    client.get(&url).send().await?.json().await
}

