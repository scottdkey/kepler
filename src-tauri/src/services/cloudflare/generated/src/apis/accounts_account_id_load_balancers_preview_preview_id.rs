// API module for path: /accounts/{account_id}/load_balancers/preview/{preview_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitors_preview_result(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/preview/{preview_id}");
    client.get(&url).send().await?.json().await
}

