// API module for path: /accounts/{account_id}/browser-rendering/scrape

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn brapi_post_Scrape(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/browser-rendering/scrape");
    client.post(&url).send().await?.json().await
}

