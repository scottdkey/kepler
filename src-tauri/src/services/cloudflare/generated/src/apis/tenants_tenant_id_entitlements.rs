// API module for path: /tenants/{tenant_id}/entitlements

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Tenants_listEntitlements(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tenants/{tenant_id}/entitlements");
    client.get(&url).send().await?.json().await
}

