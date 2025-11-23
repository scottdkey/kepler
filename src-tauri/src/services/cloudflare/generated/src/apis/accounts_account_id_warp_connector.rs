// API module for path: /accounts/{account_id}/warp_connector

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_list_warp_connector_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_tunnel_create_a_warp_connector_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector");
    client.post(&url).send().await?.json().await
}

