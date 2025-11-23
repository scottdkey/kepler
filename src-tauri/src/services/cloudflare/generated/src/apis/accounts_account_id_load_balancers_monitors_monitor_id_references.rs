// API module for path: /accounts/{account_id}/load_balancers/monitors/{monitor_id}/references

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_load_balancer_monitors_list_monitor_references(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/load_balancers/monitors/{monitor_id}/references");
    client.get(&url).send().await?.json().await
}

