// API module for path: /accounts/{account_id}/custom_ns/{custom_ns_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_level_custom_nameservers_delete_account_custom_nameserver(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/custom_ns/{custom_ns_id}");
    client.delete(&url).send().await?.json().await
}

