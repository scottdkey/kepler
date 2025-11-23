// API module for path: /zones/{zone_id}/pagerules/{pagerule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_rules_get_a_page_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules/{pagerule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn page_rules_update_a_page_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules/{pagerule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn page_rules_delete_a_page_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules/{pagerule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn page_rules_edit_a_page_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules/{pagerule_id}");
    client.patch(&url).send().await?.json().await
}

