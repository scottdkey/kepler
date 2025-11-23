// API module for path: /accounts/{account_id}/cni/interconnects/{icon}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_interconnect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/interconnects/{icon}");
    client.get(&url).send().await?.json().await
}

pub async fn delete_interconnect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/interconnects/{icon}");
    client.delete(&url).send().await?.json().await
}

