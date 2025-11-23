// API module for path: /zones/{zone_id}/access/apps/{app_id}/policies/{policy_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_policies_get_an_access_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/policies/{policy_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_policies_update_an_access_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/policies/{policy_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zone_level_access_policies_delete_an_access_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/apps/{app_id}/policies/{policy_id}");
    client.delete(&url).send().await?.json().await
}

