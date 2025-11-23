// API module for path: /accounts/{account_id}/cfd_tunnel/{tunnel_id}/connectors/{connector_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_tunnel_get_cloudflare_tunnel_connector(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cfd_tunnel/{tunnel_id}/connectors/{connector_id}");
    client.get(&url).send().await?.json().await
}

