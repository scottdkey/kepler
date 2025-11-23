// API module for path: /accounts/{account_id}/images/v1/variants

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_variants_list_variants(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/variants");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_images_variants_create_a_variant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/variants");
    client.post(&url).send().await?.json().await
}

