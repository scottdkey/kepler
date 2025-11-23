// API module for path: /accounts/{account_id}/ai/run/@cf/bytedance/stable-diffusion-xl-lightning

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn workers_ai_post_run_cf_bytedance_stable_diffusion_xl_lightning(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai/run/@cf/bytedance/stable-diffusion-xl-lightning");
    client.post(&url).send().await?.json().await
}

