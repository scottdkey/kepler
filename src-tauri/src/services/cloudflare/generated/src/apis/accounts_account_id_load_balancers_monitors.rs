// API module for path: /accounts/{account_id}/load_balancers/monitors

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitors_list_monitors(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitors_create_monitor(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors");
    client.post(&url).send().await?.json().await
}

