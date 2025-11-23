// API module for path: /accounts/{account_id}/warp_connector/{tunnel_id}/token

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_get_a_warp_connector_tunnel_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/warp_connector/{tunnel_id}/token");
    client.get(&url).send().await?.json().await
}

