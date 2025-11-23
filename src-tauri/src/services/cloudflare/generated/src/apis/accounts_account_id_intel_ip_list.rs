// API module for path: /accounts/{account_id}/intel/ip-list

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_list_get_ip_lists(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/ip-list");
    client.get(&url).send().await?.json().await
}

