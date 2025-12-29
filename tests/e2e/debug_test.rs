use pact_consumer::prelude::*;
use serde_json::json;
use std::env;

#[tokio::test]
async fn test_debug_response() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();

    let mut pact_builder = PactBuilderAsync::new_v4("Debug_Consumer", "Debug_Provider");
    pact_builder.using_plugin("array-generator", None).await;
    
    let pact = pact_builder
        .interaction(
            "a simple debug request",
            "core/interaction/http",
            |mut i| async move {
                i.given("data exists");
                i.request.get().path("/test");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .body(
                        json!({
                            "users": {
                                "items": [
                                    {"name": "id", "type": "number"},
                                    {"name": "name", "type": "string"}
                                ],
                                "min": 1,
                                "max": 2
                            }
                        })
                        .to_string(),
                    );
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response = client.get(format!("{}/test", pact.url().to_string().trim_end_matches('/'))).send().await?;
    println!("Status: {}", response.status());
    println!("Headers: {:?}", response.headers());
    
    let body_text = response.text().await?;
    println!("Raw response body: {}", body_text);
    
    let body: serde_json::Value = serde_json::from_str(&body_text)?;
    println!("Parsed response: {:?}", body);
    
    Ok(())
}
