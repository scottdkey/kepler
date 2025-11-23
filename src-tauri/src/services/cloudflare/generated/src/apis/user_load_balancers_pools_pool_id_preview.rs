// API module for path: /user/load_balancers/pools/{pool_id}/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_pools_preview_pool(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/load_balancers/pools/{pool_id}/preview");
    client.post(&url).send().await?.json().await
}

