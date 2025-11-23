// API module for path: /zones/{zone_id}/pagerules/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn available_page_rules_settings_list_available_page_rules_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/pagerules/settings");
    client.get(&url).send().await?.json().await
}

