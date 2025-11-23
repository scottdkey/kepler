// API module for path: /accounts/{account_id}/intel/whois

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn whois_record_get_whois_record(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/whois");
    client.get(&url).send().await?.json().await
}

