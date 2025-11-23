// API module for path: /accounts/{account_id}/cni/interconnects/{icon}/loa

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_interconnect_loa(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/interconnects/{icon}/loa");
    client.get(&url).send().await?.json().await
}

