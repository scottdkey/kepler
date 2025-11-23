// API module for path: /accounts/{account_id}/addressing/regional_hostnames/regions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dls_account_regional_hostnames_account_list_regions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/regional_hostnames/regions");
    client.get(&url).send().await?.json().await
}

