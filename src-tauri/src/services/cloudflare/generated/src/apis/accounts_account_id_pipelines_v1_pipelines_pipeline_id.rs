// API module for path: /accounts/{account_id}/pipelines/v1/pipelines/{pipeline_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getV4AccountsByAccount_idPipelinesV1PipelinesByPipeline_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/pipelines/{pipeline_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteV4AccountsByAccount_idPipelinesV1PipelinesByPipeline_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pipelines/v1/pipelines/{pipeline_id}");
    client.delete(&url).send().await?.json().await
}

