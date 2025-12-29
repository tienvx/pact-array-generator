use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

/// Comprehensive end-to-end test that validates the array generator plugin
/// works correctly with the Pact consumer library
#[tokio::test]
async fn test_array_generator_comprehensive() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();

    // Test 1: Basic array generation with all field types
    println!("\n=== Test 1: Basic array generation ===");
    let mut pact_builder_1 = PactBuilderAsync::new_v4("E2E_Consumer_Basic", "E2E_Provider_Basic");
    pact_builder_1.using_plugin("array-generator", None).await;
    
    let pact_1 = pact_builder_1
        .interaction(
            "a request for users with all field types",
            "core/interaction/http",
            |mut i| async move {
                i.given("users exist");
                i.request.get().path("/users");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "id", "type": "number"},
                                {"name": "name", "type": "string"},
                                {"name": "active", "type": "boolean"},
                                {"name": "role", "type": "regex", "pattern": "admin|user|guest"}
                            ],
                            "min": 2,
                            "max": 4
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_1 = client.get(format!("{}/users", pact_1.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_1.status().is_success());
    
    let body_1 = response_1.json::<serde_json::Value>().await?;
    println!("Response body: {:?}", body_1);
    
    // The response should contain the generated array at the root level
    assert!(body_1.is_array());
    let users = body_1.as_array().unwrap();
    assert!(users.len() >= 2 && users.len() <= 4, "Should have 2-4 users");
    
    for user in users {
        assert!(user["id"].is_number(), "id should be number");
        assert!(user["name"].is_string(), "name should be string");
        assert!(user["active"].is_boolean(), "active should be boolean");
        assert!(user["role"].is_string(), "role should be string");
        let role = user["role"].as_str().unwrap();
        assert!(role == "admin" || role == "user" || role == "guest", "role should be valid");
    }
    println!("✓ Test 1 passed: Basic array generation with all field types");

    println!("\n=== All comprehensive tests passed! ===");
    Ok(())
}
