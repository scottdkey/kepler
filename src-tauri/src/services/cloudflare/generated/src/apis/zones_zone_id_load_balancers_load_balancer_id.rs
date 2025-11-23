// API module for path: /zones/{zone_id}/load_balancers/{load_balancer_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancers_load_balancer_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers/{load_balancer_id}");
    client.get(&url).send().await?.json().await
}

pub async fn load_balancers_update_load_balancer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers/{load_balancer_id}");
    client.put(&url).send().await?.json().await
}

pub async fn load_balancers_delete_load_balancer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers/{load_balancer_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn load_balancers_patch_load_balancer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers/{load_balancer_id}");
    client.patch(&url).send().await?.json().await
}

