// API module for path: /accounts/{account_id}/load_balancers/monitors/{monitor_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitors_monitor_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitors_update_monitor(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitors_delete_monitor(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitors_patch_monitor(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}");
    client.patch(&url).send().await?.json().await
}

