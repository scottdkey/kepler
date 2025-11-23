// API module for path: /zones/{zone_id}/rulesets/{ruleset_id}/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn deleteZoneRulesetRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn updateZoneRulesetRule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/{ruleset_id}/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}

