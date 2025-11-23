// API module for path: /accounts/{account_id}/mnm/vpc-flows/token

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_network_monitoring_vpc_flows_generate_authentication_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mnm/vpc-flows/token");
    client.post(&url).send().await?.json().await
}

