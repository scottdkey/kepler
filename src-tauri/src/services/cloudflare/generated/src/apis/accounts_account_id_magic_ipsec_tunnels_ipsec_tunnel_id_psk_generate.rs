// API module for path: /accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}/psk_generate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn magic_ipsec_tunnels_generate_pre_shared_key_(_psk)_for_ipsec_tunnels(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/ipsec_tunnels/{ipsec_tunnel_id}/psk_generate");
    client.post(&url).send().await?.json().await
}

