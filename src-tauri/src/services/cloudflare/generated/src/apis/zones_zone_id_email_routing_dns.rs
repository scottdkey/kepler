// API module for path: /zones/{zone_id}/email/routing/dns

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_routing_settings_email_routing_dns_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/dns");
    client.get(&url).send().await?.json().await
}

pub async fn email_routing_settings_enable_email_routing_dns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/dns");
    client.post(&url).send().await?.json().await
}

pub async fn email_routing_settings_disable_email_routing_dns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/dns");
    client.delete(&url).send().await?.json().await
}

pub async fn email_routing_settings_unlock_email_routing_dns(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/email/routing/dns");
    client.patch(&url).send().await?.json().await
}

