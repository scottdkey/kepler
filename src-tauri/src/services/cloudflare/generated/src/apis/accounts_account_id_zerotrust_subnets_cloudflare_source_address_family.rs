// API module for path: /accounts/{account_id}/zerotrust/subnets/cloudflare_source/{address_family}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_networks_subnet_update_cloudflare_source(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/subnets/cloudflare_source/{address_family}");
    client.patch(&url).send().await?.json().await
}

