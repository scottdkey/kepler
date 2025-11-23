// API module for path: /accounts/{account_id}/ai/run/@cf/runwayml/stable-diffusion-v1-5-inpainting

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_runwayml_stable_diffusion_v1_5_inpainting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/runwayml/stable-diffusion-v1-5-inpainting");
    client.post(&url).send().await?.json().await
}

