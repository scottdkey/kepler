// API module for path: /accounts/{account_id}/dns_firewall/{dns_firewall_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_firewall_dns_firewall_cluster_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dns_firewall_delete_dns_firewall_cluster(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn dns_firewall_update_dns_firewall_cluster(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}");
    client.patch(&url).send().await?.json().await
}

