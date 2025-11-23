// API module for path: /accounts/{account_id}/zerotrust/routes/hostname

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_networks_route_hostname_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/routes/hostname");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_networks_route_hostname_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/routes/hostname");
    client.post(&url).send().await?.json().await
}

