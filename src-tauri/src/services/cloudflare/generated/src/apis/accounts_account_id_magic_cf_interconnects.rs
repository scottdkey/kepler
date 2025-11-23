// API module for path: /accounts/{account_id}/magic/cf_interconnects

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_interconnects_list_interconnects(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cf_interconnects");
    client.get(&url).send().await?.json().await
}

pub async fn magic_interconnects_update_multiple_interconnects(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cf_interconnects");
    client.put(&url).send().await?.json().await
}

