// API module for path: /zones/{zone_id}/rulesets/phases/{ruleset_phase}/entrypoint

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getZoneEntrypointRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/phases/{ruleset_phase}/entrypoint");
    client.get(&url).send().await?.json().await
}

pub async fn updateZoneEntrypointRuleset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/phases/{ruleset_phase}/entrypoint");
    client.put(&url).send().await?.json().await
}

