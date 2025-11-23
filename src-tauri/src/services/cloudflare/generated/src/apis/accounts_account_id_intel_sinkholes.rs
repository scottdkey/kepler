// API module for path: /accounts/{account_id}/intel/sinkholes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn sinkhole_config_get_sinkholes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/sinkholes");
    client.get(&url).send().await?.json().await
}

