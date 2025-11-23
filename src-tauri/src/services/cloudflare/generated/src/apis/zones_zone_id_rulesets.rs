// API module for path: /zones/{zone_id}/rulesets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listZoneRulesets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets");
    client.get(&url).send().await?.json().await
}

pub async fn createZoneRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets");
    client.post(&url).send().await?.json().await
}

