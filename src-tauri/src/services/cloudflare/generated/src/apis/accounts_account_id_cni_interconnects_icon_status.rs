// API module for path: /accounts/{account_id}/cni/interconnects/{icon}/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_interconnect_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/interconnects/{icon}/status");
    client.get(&url).send().await?.json().await
}

