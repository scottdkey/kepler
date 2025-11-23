// API module for path: /zones/{zone_id}/security-center/securitytxt

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_security_txt(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/securitytxt");
    client.get(&url).send().await?.json().await
}

pub async fn update_security_txt(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/securitytxt");
    client.put(&url).send().await?.json().await
}

pub async fn delete_security_txt(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/securitytxt");
    client.delete(&url).send().await?.json().await
}

