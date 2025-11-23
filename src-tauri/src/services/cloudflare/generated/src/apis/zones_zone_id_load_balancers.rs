// API module for path: /zones/{zone_id}/load_balancers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn load_balancers_list_load_balancers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers");
    client.get(&url).send().await?.json().await
}

pub async fn load_balancers_create_load_balancer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/load_balancers");
    client.post(&url).send().await?.json().await
}

