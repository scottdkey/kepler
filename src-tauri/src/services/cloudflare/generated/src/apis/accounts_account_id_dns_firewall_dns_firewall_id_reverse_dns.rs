// API module for path: /accounts/{account_id}/dns_firewall/{dns_firewall_id}/reverse_dns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_firewall_show_dns_firewall_cluster_reverse_dns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}/reverse_dns");
    client.get(&url).send().await?.json().await
}

pub async fn dns_firewall_update_dns_firewall_cluster_reverse_dns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dns_firewall/{dns_firewall_id}/reverse_dns");
    client.patch(&url).send().await?.json().await
}

