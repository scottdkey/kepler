// API module for path: /motd

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn MOTD(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/motd");
    client.get(&url).send().await?.json().await
}

