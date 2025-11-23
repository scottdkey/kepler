// API module for path: /accounts/{account_id}/zerotrust/subnets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_networks_subnets_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/subnets");
    client.get(&url).send().await?.json().await
}

