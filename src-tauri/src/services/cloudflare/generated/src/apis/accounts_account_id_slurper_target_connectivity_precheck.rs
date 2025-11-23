// API module for path: /accounts/{account_id}/slurper/target/connectivity-precheck

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn slurper_check_target_connectivity(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/slurper/target/connectivity-precheck");
    client.put(&url).send().await?.json().await
}

