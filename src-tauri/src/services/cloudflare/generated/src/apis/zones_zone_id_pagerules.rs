// API module for path: /zones/{zone_id}/pagerules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_rules_list_page_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules");
    client.get(&url).send().await?.json().await
}

pub async fn page_rules_create_a_page_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules");
    client.post(&url).send().await?.json().await
}

