// API module for path: /accounts/{account_id}/magic/cloud/onramps/{onramp_id}/plan

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn onramps_plan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/{onramp_id}/plan");
    client.post(&url).send().await?.json().await
}

