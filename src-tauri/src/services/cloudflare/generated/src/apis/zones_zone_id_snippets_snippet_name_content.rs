// API module for path: /zones/{zone_id}/snippets/{snippet_name}/content

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getZoneSnippetContent(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/snippets/{snippet_name}/content");
    client.get(&url).send().await?.json().await
}

