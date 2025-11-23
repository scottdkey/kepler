// API module for path: /zones/{zone_id}/rulesets/{ruleset_id}/versions/{ruleset_version}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getZoneRulesetVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}/versions/{ruleset_version}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteZoneRulesetVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}/versions/{ruleset_version}");
    client.delete(&url).send().await?.json().await
}

