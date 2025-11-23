// API module for path: /accounts/{account_id}/intel/asn/{asn}/subnets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn asn_intelligence_get_asn_subnets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/asn/{asn}/subnets");
    client.get(&url).send().await?.json().await
}

