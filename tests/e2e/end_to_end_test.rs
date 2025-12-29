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
                            "users": [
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
    
    let client = reqwest::Client::new();
    let response_1 = client.get(pact_1.url()).send().await?;
    assert!(response_1.status().is_success());
    
    let body_1 = response_1.json::<serde_json::Value>().await?;
    assert!(body_1["users"].is_array());
    let users = body_1["users"].as_array().unwrap();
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
    
    // Test 2: Empty array
    println!("\n=== Test 2: Empty array generation ===");
    let mut pact_builder_2 = PactBuilderAsync::new_v4("E2E_Consumer_Empty", "E2E_Provider_Empty");
    pact_builder_2.using_plugin("array-generator", None).await;
    
    let pact_2 = pact_builder_2
        .interaction(
            "a request for empty results",
            "core/interaction/http",
            |mut i| async move {
                i.given("no results");
                i.request.get().path("/empty");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "results": [
                                {"name": "id", "type": "number"}
                            ],
                            "min": 0,
                            "max": 0
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_2 = client.get(format!("{}{}", pact_2.url(), "/empty")).send().await?;
    assert!(response_2.status().is_success());
    
    let body_2 = response_2.json::<serde_json::Value>().await?;
    assert!(body_2["results"].is_array());
    let results = body_2["results"].as_array().unwrap();
    assert_eq!(results.len(), 0, "Should have empty array");
    println!("✓ Test 2 passed: Empty array generation");
    
    // Test 3: Single item array
    println!("\n=== Test 3: Single item array ===");
    let mut pact_builder_3 = PactBuilderAsync::new_v4("E2E_Consumer_Single", "E2E_Provider_Single");
    pact_builder_3.using_plugin("array-generator", None).await;
    
    let pact_3 = pact_builder_3
        .interaction(
            "a request for single item",
            "core/interaction/http",
            |mut i| async move {
                i.given("single item exists");
                i.request.get().path("/single");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "value", "type": "string"}
                            ],
                            "min": 1,
                            "max": 1
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_3 = client.get(format!("{}{}", pact_3.url(), "/single")).send().await?;
    assert!(response_3.status().is_success());
    
    let body_3 = response_3.json::<serde_json::Value>().await?;
    assert!(body_3["items"].is_array());
    let items = body_3["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "Should have exactly 1 item");
    assert!(items[0]["value"].is_string(), "value should be string");
    println!("✓ Test 3 passed: Single item array");
    
    // Test 4: Array without field names (default names)
    println!("\n=== Test 4: Array without field names ===");
    let mut pact_builder_4 = PactBuilderAsync::new_v4("E2E_Consumer_Default", "E2E_Provider_Default");
    pact_builder_4.using_plugin("array-generator", None).await;
    
    let pact_4 = pact_builder_4
        .interaction(
            "a request with default field names",
            "core/interaction/http",
            |mut i| async move {
                i.given("data exists");
                i.request.get().path("/default");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "data": [
                                {"type": "number"},
                                {"type": "string"},
                                {"type": "boolean"}
                            ],
                            "min": 2,
                            "max": 3
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_4 = client.get(format!("{}{}", pact_4.url(), "/default")).send().await?;
    assert!(response_4.status().is_success());
    
    let body_4 = response_4.json::<serde_json::Value>().await?;
    assert!(body_4["data"].is_array());
    let data = body_4["data"].as_array().unwrap();
    assert!(data.len() >= 2 && data.len() <= 3, "Should have 2-3 items");
    
    for item in data {
        assert!(item["field_0"].is_number(), "field_0 should be number");
        assert!(item["field_1"].is_string(), "field_1 should be string");
        assert!(item["field_2"].is_boolean(), "field_2 should be boolean");
    }
    println!("✓ Test 4 passed: Array without field names");
    
    // Test 5: Multiple interactions in one pact
    println!("\n=== Test 5: Multiple interactions ===");
    let mut pact_builder_5 = PactBuilderAsync::new_v4("E2E_Consumer_Multi", "E2E_Provider_Multi");
    pact_builder_5.using_plugin("array-generator", None).await;
    
    let pact_5 = pact_builder_5
        .interaction(
            "first interaction",
            "core/interaction/http",
            |mut i| async move {
                i.given("first data exists");
                i.request.get().path("/first");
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
        .interaction(
            "second interaction",
            "core/interaction/http",
            |mut i| async move {
                i.given("second data exists");
                i.request.get().path("/second");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "name", "type": "string"}
                            ],
                            "min": 3,
                            "max": 5
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_5a = client.get(format!("{}{}", pact_5.url(), "/first")).send().await?;
    assert!(response_5a.status().is_success());
    let body_5a = response_5a.json::<serde_json::Value>().await?;
    let items_5a = body_5a["items"].as_array().unwrap();
    assert!(items_5a.len() >= 1 && items_5a.len() <= 2, "First should have 1-2 items");
    
    let response_5b = client.get(format!("{}{}", pact_5.url(), "/second")).send().await?;
    assert!(response_5b.status().is_success());
    let body_5b = response_5b.json::<serde_json::Value>().await?;
    let items_5b = body_5b["items"].as_array().unwrap();
    assert!(items_5b.len() >= 3 && items_5b.len() <= 5, "Second should have 3-5 items");
    
    println!("✓ Test 5 passed: Multiple interactions");
    
    println!("\n=== All tests passed! ===");
    Ok(())
}

/// Additional end-to-end test for edge cases
#[tokio::test]
async fn test_array_generator_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    // Test 6: Large array generation
    println!("\n=== Test 6: Large array generation ===");
    let mut pact_builder_6 = PactBuilderAsync::new_v4("E2E_Consumer_Large", "E2E_Provider_Large");
    pact_builder_6.using_plugin("array-generator", None).await;
    
    let pact_6 = pact_builder_6
        .interaction(
            "a request for many items",
            "core/interaction/http",
            |mut i| async move {
                i.given("many items exist");
                i.request.get().path("/large");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "id", "type": "number"},
                                {"name": "description", "type": "string"}
                            ],
                            "min": 10,
                            "max": 20
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_6 = client.get(format!("{}{}", pact_6.url(), "/large")).send().await?;
    assert!(response_6.status().is_success());
    
    let body_6 = response_6.json::<serde_json::Value>().await?;
    let items = body_6["items"].as_array().unwrap();
    assert!(items.len() >= 10 && items.len() <= 20, "Should have 10-20 items");
    
    for item in items {
        assert!(item["id"].is_number(), "id should be number");
        assert!(item["description"].is_string(), "description should be string");
    }
    println!("✓ Test 6 passed: Large array generation");
    
    // Test 7: Array with regex pattern having single value
    println!("\n=== Test 7: Regex with single value ===");
    let mut pact_builder_7 = PactBuilderAsync::new_v4("E2E_Consumer_RegexSingle", "E2E_Provider_RegexSingle");
    pact_builder_7.using_plugin("array-generator", None).await;
    
    let pact_7 = pact_builder_7
        .interaction(
            "a request with single regex value",
            "core/interaction/http",
            |mut i| async move {
                i.given("status exists");
                i.request.get().path("/status");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "statuses": [
                                {"name": "status", "type": "regex", "pattern": "active"}
                            ],
                            "min": 2,
                            "max": 3
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_7 = client.get(format!("{}{}", pact_7.url(), "/status")).send().await?;
    assert!(response_7.status().is_success());
    
    let body_7 = response_7.json::<serde_json::Value>().await?;
    let statuses = body_7["statuses"].as_array().unwrap();
    assert!(statuses.len() >= 2 && statuses.len() <= 3);
    
    for status in statuses {
        let status_value = status["status"].as_str().unwrap();
        assert_eq!(status_value, "active", "status should be 'active'");
    }
    println!("✓ Test 7 passed: Regex with single value");
    
    // Test 8: Array with mixed field types
    println!("\n=== Test 8: Mixed field types ===");
    let mut pact_builder_8 = PactBuilderAsync::new_v4("E2E_Consumer_Mixed", "E2E_Provider_Mixed");
    pact_builder_8.using_plugin("array-generator", None).await;
    
    let pact_8 = pact_builder_8
        .interaction(
            "a request for mixed data",
            "core/interaction/http",
            |mut i| async move {
                i.given("mixed data exists");
                i.request.get().path("/mixed");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "data": [
                                {"name": "numeric_id", "type": "number"},
                                {"name": "text_value", "type": "string"},
                                {"name": "is_active", "type": "boolean"},
                                {"name": "category", "type": "regex", "pattern": "A|B|C|D"},
                                {"name": "priority", "type": "number"}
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
    
    let response_8 = client.get(format!("{}{}", pact_8.url(), "/mixed")).send().await?;
    assert!(response_8.status().is_success());
    
    let body_8 = response_8.json::<serde_json::Value>().await?;
    let data = body_8["data"].as_array().unwrap();
    assert!(data.len() >= 1 && data.len() <= 2);
    
    for item in data {
        assert!(item["numeric_id"].is_number(), "numeric_id should be number");
        assert!(item["text_value"].is_string(), "text_value should be string");
        assert!(item["is_active"].is_boolean(), "is_active should be boolean");
        assert!(item["category"].is_string(), "category should be string");
        let category = item["category"].as_str().unwrap();
        assert!(category == "A" || category == "B" || category == "C" || category == "D", "category should be valid");
        assert!(item["priority"].is_number(), "priority should be number");
    }
    println!("✓ Test 8 passed: Mixed field types");
    
    println!("\n=== All edge case tests passed! ===");
    Ok(())
}

/// Test for array generator with nested structures
#[tokio::test]
async fn test_array_generator_nested() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    // Test 9: Array in nested structure
    println!("\n=== Test 9: Nested array structure ===");
    let mut pact_builder_9 = PactBuilderAsync::new_v4("E2E_Consumer_Nested", "E2E_Provider_Nested");
    pact_builder_9.using_plugin("array-generator", None).await;
    
    let pact_9 = pact_builder_9
        .interaction(
            "a request for nested data",
            "core/interaction/http",
            |mut i| async move {
                i.given("nested data exists");
                i.request.get().path("/nested");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "response": {
                                "metadata": {
                                    "total": 5,
                                    "page": 1
                                },
                                "results": [
                                    {"name": "id", "type": "number"},
                                    {"name": "name", "type": "string"}
                                ],
                                "min": 1,
                                "max": 3
                            }
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_9 = client.get(format!("{}{}", pact_9.url(), "/nested")).send().await?;
    assert!(response_9.status().is_success());
    
    let body_9 = response_9.json::<serde_json::Value>().await?;
    assert!(body_9["response"].is_object());
    let response = body_9["response"].as_object().unwrap();
    assert!(response["metadata"].is_object());
    assert!(response["results"].is_array());
    
    let results = response["results"].as_array().unwrap();
    assert!(results.len() >= 1 && results.len() <= 3);
    
    for result in results {
        assert!(result["id"].is_number(), "id should be number");
        assert!(result["name"].is_string(), "name should be string");
    }
    println!("✓ Test 9 passed: Nested array structure");
    
    println!("\n=== All nested tests passed! ===");
    Ok(())
}

/// Test for array generator with complex regex patterns
#[tokio::test]
async fn test_array_generator_complex_regex() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    // Test 10: Complex regex patterns
    println!("\n=== Test 10: Complex regex patterns ===");
    let mut pact_builder_10 = PactBuilderAsync::new_v4("E2E_Consumer_ComplexRegex", "E2E_Provider_ComplexRegex");
    pact_builder_10.using_plugin("array-generator", None).await;
    
    let pact_10 = pact_builder_10
        .interaction(
            "a request with complex regex",
            "core/interaction/http",
            |mut i| async move {
                i.given("complex data exists");
                i.request.get().path("/complex");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {
                                    "name": "status",
                                    "type": "regex",
                                    "pattern": "pending|approved|rejected|cancelled|completed"
                                }
                            ],
                            "min": 3,
                            "max": 5
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_10 = client.get(format!("{}{}", pact_10.url(), "/complex")).send().await?;
    assert!(response_10.status().is_success());
    
    let body_10 = response_10.json::<serde_json::Value>().await?;
    let items = body_10["items"].as_array().unwrap();
    assert!(items.len() >= 3 && items.len() <= 5);
    
    let valid_statuses = vec!["pending", "approved", "rejected", "cancelled", "completed"];
    for item in items {
        let status = item["status"].as_str().unwrap();
        assert!(valid_statuses.contains(&status), "status should be one of the valid values");
    }
    println!("✓ Test 10 passed: Complex regex patterns");
    
    println!("\n=== All complex regex tests passed! ===");
    Ok(())
}
