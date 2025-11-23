// API module for path: /accounts/{account_id}/magic/cf_interconnects/{cf_interconnect_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_interconnects_list_interconnect_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cf_interconnects/{cf_interconnect_id}");
    client.get(&url).send().await?.json().await
}

pub async fn magic_interconnects_update_interconnect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cf_interconnects/{cf_interconnect_id}");
    client.put(&url).send().await?.json().await
}

