// API module for path: /accounts/{account_id}/dns_firewall/{dns_firewall_id}/dns_analytics/report

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_firewall_analytics_table(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}/dns_analytics/report");
    client.get(&url).send().await?.json().await
}

