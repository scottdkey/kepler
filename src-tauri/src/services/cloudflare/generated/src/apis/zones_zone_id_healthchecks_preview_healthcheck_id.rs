// API module for path: /zones/{zone_id}/healthchecks/preview/{healthcheck_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn health_checks_health_check_preview_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/healthchecks/preview/{healthcheck_id}");
    client.get(&url).send().await?.json().await
}

pub async fn health_checks_delete_preview_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/healthchecks/preview/{healthcheck_id}");
    client.delete(&url).send().await?.json().await
}

