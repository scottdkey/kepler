// API module for path: /accounts/{account_id}/load_balancers/pools

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_pools_list_pools(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_pools_create_pool(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools");
    client.post(&url).send().await?.json().await
}

pub async fn account_load_balancer_pools_patch_pools(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools");
    client.patch(&url).send().await?.json().await
}

