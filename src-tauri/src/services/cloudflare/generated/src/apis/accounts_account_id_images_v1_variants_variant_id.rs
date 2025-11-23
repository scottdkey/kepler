// API module for path: /accounts/{account_id}/images/v1/variants/{variant_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_images_variants_variant_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/variants/{variant_id}");
    client.get(&url).send().await?.json().await
}

pub async fn cloudflare_images_variants_delete_a_variant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/variants/{variant_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn cloudflare_images_variants_update_a_variant(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/images/v1/variants/{variant_id}");
    client.patch(&url).send().await?.json().await
}

