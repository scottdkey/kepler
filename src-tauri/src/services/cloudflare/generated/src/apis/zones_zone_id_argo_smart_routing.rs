// API module for path: /zones/{zone_id}/argo/smart_routing

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn argo_smart_routing_get_argo_smart_routing_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/argo/smart_routing");
    client.get(&url).send().await?.json().await
}

pub async fn argo_smart_routing_patch_argo_smart_routing_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/argo/smart_routing");
    client.patch(&url).send().await?.json().await
}

