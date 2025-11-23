// API module for path: /user/load_balancers/pools/{pool_id}/references

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancer_pools_list_pool_references(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/load_balancers/pools/{pool_id}/references");
    client.get(&url).send().await?.json().await
}

