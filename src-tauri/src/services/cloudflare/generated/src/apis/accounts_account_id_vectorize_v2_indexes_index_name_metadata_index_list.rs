// API module for path: /accounts/{account_id}/vectorize/v2/indexes/{index_name}/metadata_index/list

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn vectorize_list_metadata_indexes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/vectorize/v2/indexes/{index_name}/metadata_index/list");
    client.get(&url).send().await?.json().await
}

