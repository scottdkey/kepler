// API module for path: /accounts/{account_id}/ai/run/@cf/lykon/dreamshaper-8-lcm

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_lykon_dreamshaper_8_lcm(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/lykon/dreamshaper-8-lcm");
    client.post(&url).send().await?.json().await
}

