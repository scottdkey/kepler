// API module for path: /accounts/{account_id}/ai/run/@cf/black-forest-labs/flux-1-schnell

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_black_forest_labs_flux_1_schnell(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/black-forest-labs/flux-1-schnell");
    client.post(&url).send().await?.json().await
}

