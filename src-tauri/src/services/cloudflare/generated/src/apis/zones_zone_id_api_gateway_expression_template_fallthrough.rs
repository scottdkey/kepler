// API module for path: /zones/{zone_id}/api_gateway/expression-template/fallthrough

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_expression_templates_fallthrough(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/expression-template/fallthrough");
    client.post(&url).send().await?.json().await
}

