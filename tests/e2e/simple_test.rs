use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;
use log;
use env_logger;

#[tokio::test]
async fn test_simple() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    env::set_var("RUST_LOG", "debug");
    env_logger::init();
    
    let mut pact_builder = PactBuilderAsync::new_v4("Simple_Consumer", "Simple_Provider");
    pact_builder.using_plugin("array-generator", None).await;
    
    let pact = pact_builder
        .interaction(
            "a simple request",
            "core/interaction/http",
            |mut i| async move {
                i.given("data exists");
                i.request.get().path("/test");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "id", "type": "number"}
                            ],
                            "min": 1,
                            "max": 2
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    println!("Mock server URL: {}", pact.url());
    
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}/test", pact.url().to_string().trim_end_matches('/')))
        .send()
        .await?;
    
    let status = response.status();
    println!("Response status: {}", status);
    let body = response.text().await?;
    println!("Response body: {}", body);
    
    assert!(status.is_success());
    assert!(!body.is_empty(), "Response body should not be empty");
    
    Ok(())
}
