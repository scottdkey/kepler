// API module for path: /accounts/{account_id}/tunnels

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_list_all_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tunnels");
    client.get(&url).send().await?.json().await
}

