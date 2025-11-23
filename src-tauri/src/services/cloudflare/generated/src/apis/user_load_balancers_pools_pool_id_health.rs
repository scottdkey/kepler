// API module for path: /user/load_balancers/pools/{pool_id}/health

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_pools_pool_health_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/load_balancers/pools/{pool_id}/health");
    client.get(&url).send().await?.json().await
}

