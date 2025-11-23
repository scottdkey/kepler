// API module for path: /accounts/{account_id}/magic/cloud/onramps/magic_wan_address_space

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn onramps_mwan_addr_space_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/magic_wan_address_space");
    client.get(&url).send().await?.json().await
}

pub async fn onramps_mwan_addr_space_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/magic_wan_address_space");
    client.put(&url).send().await?.json().await
}

pub async fn onramps_mwan_addr_space_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/onramps/magic_wan_address_space");
    client.patch(&url).send().await?.json().await
}

