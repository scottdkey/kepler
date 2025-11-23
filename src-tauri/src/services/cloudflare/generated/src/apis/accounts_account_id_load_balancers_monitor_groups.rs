// API module for path: /accounts/{account_id}/load_balancers/monitor_groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitor_groups_list_monitor_groups(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups");
    client.get(&url).send().await?.json().await
}

pub async fn account_load_balancer_monitor_groups_create_monitor_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitor_groups");
    client.post(&url).send().await?.json().await
}

