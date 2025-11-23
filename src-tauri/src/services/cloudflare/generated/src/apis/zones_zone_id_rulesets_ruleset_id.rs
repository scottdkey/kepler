// API module for path: /zones/{zone_id}/rulesets/{ruleset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getZoneRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn updateZoneRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteZoneRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}");
    client.delete(&url).send().await?.json().await
}

