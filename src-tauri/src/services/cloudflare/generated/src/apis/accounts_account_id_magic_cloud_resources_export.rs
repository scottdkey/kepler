// API module for path: /accounts/{account_id}/magic/cloud/resources/export

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn resources_catalog_export(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/resources/export");
    client.get(&url).send().await?.json().await
}

