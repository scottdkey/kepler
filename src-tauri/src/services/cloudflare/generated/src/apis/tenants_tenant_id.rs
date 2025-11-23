// API module for path: /tenants/{tenant_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Tenants_retrieveTenant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tenants/{tenant_id}");
    client.get(&url).send().await?.json().await
}

