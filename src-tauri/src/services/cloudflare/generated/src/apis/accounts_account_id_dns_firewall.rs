// API module for path: /accounts/{account_id}/dns_firewall

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_firewall_list_dns_firewall_clusters(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall");
    client.get(&url).send().await?.json().await
}

pub async fn dns_firewall_create_dns_firewall_cluster(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall");
    client.post(&url).send().await?.json().await
}

