// API module for path: /zones/{zone_id}/access/apps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_applications_list_access_applications(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_applications_add_a_bookmark_application(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps");
    client.post(&url).send().await?.json().await
}

