// API module for path: /radar/ranking/domain/{domain}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ranking_domain_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ranking/domain/{domain}");
    client.get(&url).send().await?.json().await
}

