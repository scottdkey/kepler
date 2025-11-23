// API module for path: /accounts/{account_id}/ai/run/@cf/stabilityai/stable-diffusion-xl-base-1.0

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_stabilityai_stable_diffusion_xl_base_1_0(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/stabilityai/stable-diffusion-xl-base-1.0");
    client.post(&url).send().await?.json().await
}

