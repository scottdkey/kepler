// API module for path: /accounts/{account_id}/pay-per-crawl/publisher/stripe

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pay_per_crawl.publisherGetStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/publisher/stripe");
    client.get(&url).send().await?.json().await
}

pub async fn pay_per_crawl.publisherCreateStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/publisher/stripe");
    client.post(&url).send().await?.json().await
}

pub async fn pay_per_crawl.publisherDeleteStripeConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/publisher/stripe");
    client.delete(&url).send().await?.json().await
}

