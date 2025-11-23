// API module for path: /accounts/{account_id}/load_balancers/monitor_groups/{monitor_group_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitor_groups_monitor_group_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups/{monitor_group_id}");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitor_groups_update_monitor_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups/{monitor_group_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitor_groups_delete_monitor_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups/{monitor_group_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitor_groups_patch_monitor_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups/{monitor_group_id}");
    client.patch(&url).send().await?.json().await
}

