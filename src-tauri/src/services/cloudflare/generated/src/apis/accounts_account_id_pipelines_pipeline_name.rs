// API module for path: /accounts/{account_id}/pipelines/{pipeline_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getV4AccountsByAccount_idPipelinesByPipeline_name_deprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/{pipeline_name}");
    client.get(&url).send().await?.json().await
}

pub async fn putV4AccountsByAccount_idPipelinesByPipeline_name_deprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/{pipeline_name}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteV4AccountsByAccount_idPipelinesByPipeline_name_deprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/{pipeline_name}");
    client.delete(&url).send().await?.json().await
}

