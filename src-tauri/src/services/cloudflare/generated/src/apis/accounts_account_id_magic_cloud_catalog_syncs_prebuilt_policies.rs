// API module for path: /accounts/{account_id}/magic/cloud/catalog-syncs/prebuilt-policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn catalog_syncs_prebuilt_policies_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/magic/cloud/catalog-syncs/prebuilt-policies");
    client.get(&url).send().await?.json().await
}

