// API module for path: /tenants/{tenant_id}/account_types

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Tenants_validAccountTypes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tenants/{tenant_id}/account_types");
    client.get(&url).send().await?.json().await
}

