// API module for path: /zones/{zone_id}/snippets/{snippet_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getZoneSnippet(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/{snippet_name}");
    client.get(&url).send().await?.json().await
}

pub async fn updateZoneSnippet(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/{snippet_name}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteZoneSnippet(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/{snippet_name}");
    client.delete(&url).send().await?.json().await
}

