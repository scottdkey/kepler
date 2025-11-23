// API module for path: /zones/{zone_id}/access/apps/{app_id}/revoke_tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_applications_revoke_service_tokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/revoke_tokens");
    client.post(&url).send().await?.json().await
}

