// API module for path: /accounts/{account_id}/load_balancers/pools/{pool_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_pools_pool_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools/{pool_id}");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_pools_update_pool(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools/{pool_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_load_balancer_pools_delete_pool(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools/{pool_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn account_load_balancer_pools_patch_pool(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/pools/{pool_id}");
    client.patch(&url).send().await?.json().await
}

