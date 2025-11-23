// API module for path: /zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn smart_shield_health_check_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}");
    client.get(&url).send().await?.json().await
}

pub async fn smart_shield_update_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}");
    client.put(&url).send().await?.json().await
}

pub async fn smart_shield_delete_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn smart_shield_patch_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}");
    client.patch(&url).send().await?.json().await
}

