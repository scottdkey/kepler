// API module for path: /accounts/{account_id}/magic/gre_tunnels

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_gre_tunnels_list_gre_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels");
    client.get(&url).send().await?.json().await
}

pub async fn magic_gre_tunnels_create_gre_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels");
    client.post(&url).send().await?.json().await
}

pub async fn magic_gre_tunnels_update_multiple_gre_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/gre_tunnels");
    client.put(&url).send().await?.json().await
}

