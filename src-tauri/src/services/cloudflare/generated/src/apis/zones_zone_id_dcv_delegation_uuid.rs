// API module for path: /zones/{zone_id}/dcv_delegation/uuid

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dcv_delegation_uuid_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dcv_delegation/uuid");
    client.get(&url).send().await?.json().await
}

