// API module for path: /accounts/{account_id}/cfd_tunnel/{tunnel_id}/connections

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_list_cloudflare_tunnel_connections(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cfd_tunnel/{tunnel_id}/connections");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_tunnel_clean_up_cloudflare_tunnel_connections(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cfd_tunnel/{tunnel_id}/connections");
    client.delete(&url).send().await?.json().await
}

