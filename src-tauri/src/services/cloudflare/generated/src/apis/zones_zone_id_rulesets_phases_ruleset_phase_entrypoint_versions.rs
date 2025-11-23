// API module for path: /zones/{zone_id}/rulesets/phases/{ruleset_phase}/entrypoint/versions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listZoneEntrypointRulesetVersions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rulesets/phases/{ruleset_phase}/entrypoint/versions");
    client.get(&url).send().await?.json().await
}

