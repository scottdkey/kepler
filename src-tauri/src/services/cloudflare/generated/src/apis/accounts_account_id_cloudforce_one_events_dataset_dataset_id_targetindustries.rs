// API module for path: /accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}/targetIndustries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_TargetIndustryListByDataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cloudforce-one/events/dataset/{dataset_id}/targetIndustries");
    client.get(&url).send().await?.json().await
}

