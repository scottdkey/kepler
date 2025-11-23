// API module for path: /zones/{zone_id}/access/groups

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_groups_list_access_groups(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/groups");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_groups_create_an_access_group(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/groups");
    client.post(&url).send().await?.json().await
}

