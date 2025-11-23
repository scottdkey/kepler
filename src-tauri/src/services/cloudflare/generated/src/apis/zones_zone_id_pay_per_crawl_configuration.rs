// API module for path: /zones/{zone_id}/pay-per-crawl/configuration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pay_per_crawl.getConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pay-per-crawl/configuration");
    client.get(&url).send().await?.json().await
}

pub async fn pay_per_crawl.createConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pay-per-crawl/configuration");
    client.post(&url).send().await?.json().await
}

pub async fn pay_per_crawl.patchConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pay-per-crawl/configuration");
    client.patch(&url).send().await?.json().await
}

