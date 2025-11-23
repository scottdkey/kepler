// API module for path: /accounts/{account_id}/pay-per-crawl/crawler/stripe

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pay_per_crawl.crawlerGetStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/crawler/stripe");
    client.get(&url).send().await?.json().await
}

pub async fn pay_per_crawl.crawlerCreateStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/crawler/stripe");
    client.post(&url).send().await?.json().await
}

pub async fn pay_per_crawl.crawlerDeleteStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/crawler/stripe");
    client.delete(&url).send().await?.json().await
}

