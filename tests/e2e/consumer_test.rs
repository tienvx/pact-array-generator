use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

#[tokio::test]
async fn test_consumer_with_array_generator() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);

    // Create a new V4 Pact
    let mut pact_builder = PactBuilderAsync::new_v4("E2E_Consumer", "E2E_Provider");

    // Use the array generator plugin
    pact_builder.using_plugin("array-generator", None).await;

    // Add interaction with array generator
    let pact = pact_builder
        .interaction(
            "a request for users",
            "core/interaction/http",
            |mut i| async move {
                i.given("users exist in the database");
                
                i.request
                    .get()
                    .path("/users");
                
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {
                                    "name": "age",
                                    "type": "number"
                                },
                                {
                                    "name": "name",
                                    "type": "string"
                                },
                                {
                                    "name": "active",
                                    "type": "boolean"
                                }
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

    // Make a request to the mock server
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}/users", pact.url().to_string().trim_end_matches('/')))
        .send()
        .await?;
    
    assert!(response.status().is_success());
    
    let body_text = response.text().await?;
    println!("Raw response body: {}", body_text);
    
    let body: serde_json::Value = serde_json::from_str(&body_text)?;
    println!("Parsed response body: {:?}", body);
    
    // Verify the response structure
    assert!(body["users"].is_array());
    let users = body["users"].as_array().unwrap();
    
    // Should have between 2 and 4 users
    assert!(users.len() >= 2 && users.len() <= 4);
    
    // Each user should have the expected fields
    for user in users {
        assert!(user["age"].is_number());
        assert!(user["name"].is_string());
        assert!(user["active"].is_boolean());
    }
    
    Ok(())
}
