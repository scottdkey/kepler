// API module for path: /accounts/{account_id}/warp_connector/{tunnel_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_get_a_warp_connector_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector/{tunnel_id}");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_tunnel_delete_a_warp_connector_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector/{tunnel_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn cloudflare_tunnel_update_a_warp_connector_tunnel(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector/{tunnel_id}");
    client.patch(&url).send().await?.json().await
}

