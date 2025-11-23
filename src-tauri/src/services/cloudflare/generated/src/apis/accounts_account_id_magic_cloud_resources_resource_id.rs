// API module for path: /accounts/{account_id}/magic/cloud/resources/{resource_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn resources_catalog_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/resources/{resource_id}");
    client.get(&url).send().await?.json().await
}

