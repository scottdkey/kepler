// API module for path: /zones/{zone_id}/access/apps/{app_id}/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_applications_put_update_access_application_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/settings");
    client.put(&url).send().await?.json().await
}

pub async fn zone_level_access_applications_patch_update_access_application_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/settings");
    client.patch(&url).send().await?.json().await
}

