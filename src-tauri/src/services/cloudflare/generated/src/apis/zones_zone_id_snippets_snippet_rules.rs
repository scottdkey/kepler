// API module for path: /zones/{zone_id}/snippets/snippet_rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listZoneSnippetRules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/snippet_rules");
    client.get(&url).send().await?.json().await
}

pub async fn updateZoneSnippetRules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/snippet_rules");
    client.put(&url).send().await?.json().await
}

pub async fn deleteZoneSnippetRules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/snippet_rules");
    client.delete(&url).send().await?.json().await
}

