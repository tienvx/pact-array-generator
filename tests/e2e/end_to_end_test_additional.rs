use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

/// Additional end-to-end tests for edge cases and advanced scenarios
#[tokio::test]
async fn test_array_generator_additional_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();

    // Test 11: Array with very large min/max range
    println!("\n=== Test 11: Very large array range ===");
    let mut pact_builder_11 = PactBuilderAsync::new_v4("E2E_Consumer_LargeRange", "E2E_Provider_LargeRange");
    pact_builder_11.using_plugin("array-generator", None).await;
    
    let pact_11 = pact_builder_11
        .interaction(
            "a request for very large array",
            "core/interaction/http",
            |mut i| async move {
                i.given("many items exist");
                i.request.get().path("/huge");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "id", "type": "number"},
                                {"name": "value", "type": "string"}
                            ],
                            "min": 50,
                            "max": 100
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_11 = client.get(format!("{}/huge", pact_11.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_11.status().is_success());
    
    let body_11 = response_11.json::<serde_json::Value>().await?;
    let items = body_11["items"].as_array().unwrap();
    assert!(items.len() >= 50 && items.len() <= 100, "Should have 50-100 items");
    
    for item in items {
        assert!(item["id"].is_number(), "id should be number");
        assert!(item["value"].is_string(), "value should be string");
    }
    println!("✓ Test 11 passed: Very large array range");

    // Test 12: Array with single field only
    println!("\n=== Test 12: Single field array ===");
    let mut pact_builder_12 = PactBuilderAsync::new_v4("E2E_Consumer_SingleField", "E2E_Provider_SingleField");
    pact_builder_12.using_plugin("array-generator", None).await;
    
    let pact_12 = pact_builder_12
        .interaction(
            "a request with single field",
            "core/interaction/http",
            |mut i| async move {
                i.given("single field data exists");
                i.request.get().path("/singlefield");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "values": [
                                {"name": "value", "type": "number"}
                            ],
                            "min": 3,
                            "max": 7
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_12 = client.get(format!("{}/singlefield", pact_12.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_12.status().is_success());
    
    let body_12 = response_12.json::<serde_json::Value>().await?;
    let values = body_12["values"].as_array().unwrap();
    assert!(values.len() >= 3 && values.len() <= 7);
    
    for value in values {
        assert!(value["value"].is_number(), "value should be number");
        assert_eq!(value.as_object().unwrap().len(), 1, "Should have only one field");
    }
    println!("✓ Test 12 passed: Single field array");

    // Test 13: Array with many fields (stress test)
    println!("\n=== Test 13: Many fields stress test ===");
    let mut pact_builder_13 = PactBuilderAsync::new_v4("E2E_Consumer_ManyFields", "E2E_Provider_ManyFields");
    pact_builder_13.using_plugin("array-generator", None).await;
    
    let pact_13 = pact_builder_13
        .interaction(
            "a request with many fields",
            "core/interaction/http",
            |mut i| async move {
                i.given("complex data exists");
                i.request.get().path("/manyfields");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "data": [
                                {"name": "field1", "type": "number"},
                                {"name": "field2", "type": "string"},
                                {"name": "field3", "type": "boolean"},
                                {"name": "field4", "type": "number"},
                                {"name": "field5", "type": "string"},
                                {"name": "field6", "type": "regex", "pattern": "A|B|C"},
                                {"name": "field7", "type": "boolean"},
                                {"name": "field8", "type": "number"},
                                {"name": "field9", "type": "string"},
                                {"name": "field10", "type": "regex", "pattern": "X|Y|Z"},
                                {"name": "field11", "type": "number"},
                                {"name": "field12", "type": "string"},
                                {"name": "field13", "type": "boolean"},
                                {"name": "field14", "type": "number"},
                                {"name": "field15", "type": "string"}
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
    
    let response_13 = client.get(format!("{}/manyfields", pact_13.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_13.status().is_success());
    
    let body_13 = response_13.json::<serde_json::Value>().await?;
    let data = body_13["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    
    let item = &data[0];
    assert_eq!(item.as_object().unwrap().len(), 15, "Should have 15 fields");
    assert!(item["field1"].is_number());
    assert!(item["field2"].is_string());
    assert!(item["field3"].is_boolean());
    assert!(item["field4"].is_number());
    assert!(item["field5"].is_string());
    assert!(item["field6"].is_string());
    assert!(item["field7"].is_boolean());
    assert!(item["field8"].is_number());
    assert!(item["field9"].is_string());
    assert!(item["field10"].is_string());
    assert!(item["field11"].is_number());
    assert!(item["field12"].is_string());
    assert!(item["field13"].is_boolean());
    assert!(item["field14"].is_number());
    assert!(item["field15"].is_string());
    println!("✓ Test 13 passed: Many fields stress test");

    println!("\n=== All additional edge case tests passed! ===");
    Ok(())
}

/// Test for array generator with special characters and edge cases
#[tokio::test]
async fn test_array_generator_special_cases() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Test 14: Array with regex pattern containing special characters
    println!("\n=== Test 14: Regex with special characters ===");
    let mut pact_builder_14 = PactBuilderAsync::new_v4("E2E_Consumer_SpecialRegex", "E2E_Provider_SpecialRegex");
    pact_builder_14.using_plugin("array-generator", None).await;
    
    let pact_14 = pact_builder_14
        .interaction(
            "a request with special characters in regex",
            "core/interaction/http",
            |mut i| async move {
                i.given("special data exists");
                i.request.get().path("/special");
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
                                    "pattern": "pending-review|approved|rejected-cancelled|completed-final"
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
    
    let response_14 = client.get(format!("{}/special", pact_14.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_14.status().is_success());
    
    let body_14 = response_14.json::<serde_json::Value>().await?;
    let items = body_14["items"].as_array().unwrap();
    assert!(items.len() >= 2 && items.len() <= 4);
    
    let valid_statuses = vec![
        "pending-review", "approved", "rejected-cancelled", "completed-final"
    ];
    for item in items {
        let status = item["status"].as_str().unwrap();
        assert!(valid_statuses.contains(&status), "status '{}' should be valid", status);
    }
    println!("✓ Test 14 passed: Regex with special characters");

    // Test 15: Array with field names containing underscores and numbers
    println!("\n=== Test 15: Field names with underscores and numbers ===");
    let mut pact_builder_15 = PactBuilderAsync::new_v4("E2E_Consumer_SpecialNames", "E2E_Provider_SpecialNames");
    pact_builder_15.using_plugin("array-generator", None).await;
    
    let pact_15 = pact_builder_15
        .interaction(
            "a request with special field names",
            "core/interaction/http",
            |mut i| async move {
                i.given("special named data exists");
                i.request.get().path("/specialnames");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "data": [
                                {"name": "user_id_123", "type": "number"},
                                {"name": "first_name", "type": "string"},
                                {"name": "last_name", "type": "string"},
                                {"name": "is_active_status", "type": "boolean"},
                                {"name": "user_role_type", "type": "regex", "pattern": "admin|user|guest"}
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
    
    let response_15 = client.get(format!("{}/specialnames", pact_15.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_15.status().is_success());
    
    let body_15 = response_15.json::<serde_json::Value>().await?;
    let data = body_15["data"].as_array().unwrap();
    assert!(data.len() >= 1 && data.len() <= 2);
    
    for item in data {
        assert!(item["user_id_123"].is_number(), "user_id_123 should be number");
        assert!(item["first_name"].is_string(), "first_name should be string");
        assert!(item["last_name"].is_string(), "last_name should be string");
        assert!(item["is_active_status"].is_boolean(), "is_active_status should be boolean");
        assert!(item["user_role_type"].is_string(), "user_role_type should be string");
        let role = item["user_role_type"].as_str().unwrap();
        assert!(role == "admin" || role == "user" || role == "guest", "role should be valid");
    }
    println!("✓ Test 15 passed: Field names with underscores and numbers");

    // Test 16: Array with boolean fields only
    println!("\n=== Test 16: Boolean fields only ===");
    let mut pact_builder_16 = PactBuilderAsync::new_v4("E2E_Consumer_BooleanOnly", "E2E_Provider_BooleanOnly");
    pact_builder_16.using_plugin("array-generator", None).await;
    
    let pact_16 = pact_builder_16
        .interaction(
            "a request with boolean fields only",
            "core/interaction/http",
            |mut i| async move {
                i.given("boolean data exists");
                i.request.get().path("/booleans");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "flags": [
                                {"name": "is_active", "type": "boolean"},
                                {"name": "is_verified", "type": "boolean"},
                                {"name": "is_enabled", "type": "boolean"},
                                {"name": "is_deleted", "type": "boolean"}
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
    
    let response_16 = client.get(format!("{}/booleans", pact_16.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_16.status().is_success());
    
    let body_16 = response_16.json::<serde_json::Value>().await?;
    let flags = body_16["flags"].as_array().unwrap();
    assert!(flags.len() >= 2 && flags.len() <= 4);
    
    for flag in flags {
        assert!(flag["is_active"].is_boolean(), "is_active should be boolean");
        assert!(flag["is_verified"].is_boolean(), "is_verified should be boolean");
        assert!(flag["is_enabled"].is_boolean(), "is_enabled should be boolean");
        assert!(flag["is_deleted"].is_boolean(), "is_deleted should be boolean");
    }
    println!("✓ Test 16 passed: Boolean fields only");

    println!("\n=== All special case tests passed! ===");
    Ok(())
}

/// Test for array generator with nested structures and arrays
#[tokio::test]
async fn test_array_generator_nested_arrays() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Test 17: Multiple arrays in same response
    println!("\n=== Test 17: Multiple arrays in same response ===");
    let mut pact_builder_17 = PactBuilderAsync::new_v4("E2E_Consumer_MultipleArrays", "E2E_Provider_MultipleArrays");
    pact_builder_17.using_plugin("array-generator", None).await;
    
    let pact_17 = pact_builder_17
        .interaction(
            "a request with multiple arrays",
            "core/interaction/http",
            |mut i| async move {
                i.given("multiple array data exists");
                i.request.get().path("/multiple");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "users": [
                                {"name": "user_id", "type": "number"},
                                {"name": "username", "type": "string"}
                            ],
                            "min": 1,
                            "max": 3,
                            "roles": [
                                {"name": "role_name", "type": "string"}
                            ],
                            "min": 2,
                            "max": 5,
                            "permissions": [
                                {"name": "permission", "type": "regex", "pattern": "read|write|execute"}
                            ],
                            "min": 0,
                            "max": 3
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_17 = client.get(format!("{}/multiple", pact_17.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_17.status().is_success());
    
    let body_17 = response_17.json::<serde_json::Value>().await?;
    
    // Verify users array
    let users = body_17["users"].as_array().unwrap();
    assert!(users.len() >= 1 && users.len() <= 3);
    for user in users {
        assert!(user["user_id"].is_number());
        assert!(user["username"].is_string());
    }
    
    // Verify roles array
    let roles = body_17["roles"].as_array().unwrap();
    assert!(roles.len() >= 2 && roles.len() <= 5);
    for role in roles {
        assert!(role["role_name"].is_string());
    }
    
    // Verify permissions array
    let permissions = body_17["permissions"].as_array().unwrap();
    assert!(permissions.len() <= 3);
    for perm in permissions {
        let permission = perm["permission"].as_str().unwrap();
        assert!(permission == "read" || permission == "write" || permission == "execute");
    }
    
    println!("✓ Test 17 passed: Multiple arrays in same response");

    println!("\n=== All nested array tests passed! ===");
    Ok(())
}
