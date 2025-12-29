use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

/// Comprehensive end-to-end test that validates the array generator plugin
/// works correctly with the Pact consumer library
#[tokio::test]
async fn test_array_generator_basic() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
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
    
    let response_1 = client.get(format!("{}/users", pact_1.url().to_string().trim_end_matches('/'))).send().await?;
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
    
    let response_2 = client.get(format!("{}/empty", pact_2.url().to_string().trim_end_matches('/'))).send().await?;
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
    
    let response_3 = client.get(format!("{}/single", pact_3.url().to_string().trim_end_matches('/'))).send().await?;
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
    
    let response_4 = client.get(format!("{}/default", pact_4.url().to_string().trim_end_matches('/'))).send().await?;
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
    
    let response_5a = client.get(format!("{}/first", pact_5.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_5a.status().is_success());
    let body_5a = response_5a.json::<serde_json::Value>().await?;
    let items_5a = body_5a["items"].as_array().unwrap();
    assert!(items_5a.len() >= 1 && items_5a.len() <= 2, "First should have 1-2 items");
    
    let response_5b = client.get(format!("{}/second", pact_5.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_5b.status().is_success());
    let body_5b = response_5b.json::<serde_json::Value>().await?;
    let items_5b = body_5b["items"].as_array().unwrap();
    assert!(items_5b.len() >= 3 && items_5b.len() <= 5, "Second should have 3-5 items");
    
    println!("✓ Test 5 passed: Multiple interactions");
    
    println!("\n=== All basic tests passed! ===");
    Ok(())
}

/// Test for array generator with POST requests
#[tokio::test]
async fn test_array_generator_post() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 6: POST request with array generator ===");
    let mut pact_builder_6 = PactBuilderAsync::new_v4("E2E_Consumer_Post", "E2E_Provider_Post");
    pact_builder_6.using_plugin("array-generator", None).await;
    
    let pact_6 = pact_builder_6
        .interaction(
            "a POST request for products",
            "core/interaction/http",
            |mut i| async move {
                i.given("products exist");
                i.request.post().path("/products");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "products": [
                                {"name": "id", "type": "number"},
                                {"name": "title", "type": "string"},
                                {"name": "category", "type": "regex", "pattern": "electronics|books|clothing"},
                                {"name": "in_stock", "type": "boolean"}
                            ],
                            "min": 1,
                            "max": 3
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_6 = client
        .post(format!("{}/products", pact_6.url().to_string().trim_end_matches('/')))
        .header("Content-Type", "application/json")
        .json(&json!({"filter": "active"}))
        .send()
        .await?;
    
    assert!(response_6.status().is_success());
    
    let body_6 = response_6.json::<serde_json::Value>().await?;
    assert!(body_6["products"].is_array());
    let products = body_6["products"].as_array().unwrap();
    assert!(products.len() >= 1 && products.len() <= 3);
    
    for product in products {
        assert!(product["id"].is_number());
        assert!(product["title"].is_string());
        assert!(product["category"].is_string());
        let category = product["category"].as_str().unwrap();
        assert!(category == "electronics" || category == "books" || category == "clothing");
        assert!(product["in_stock"].is_boolean());
    }
    
    println!("✓ Test 6 passed: POST request with array generator");
    
    println!("\n=== All POST tests passed! ===");
    Ok(())
}

/// Test for array generator with nested structures
#[tokio::test]
async fn test_array_generator_nested() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 7: Nested array structure ===");
    let mut pact_builder_7 = PactBuilderAsync::new_v4("E2E_Consumer_Nested", "E2E_Provider_Nested");
    pact_builder_7.using_plugin("array-generator", None).await;
    
    let pact_7 = pact_builder_7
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
                            "departments": [
                                {"name": "dept_id", "type": "number"},
                                {"name": "dept_name", "type": "string"}
                            ],
                            "min": 1,
                            "max": 2,
                            "employees": [
                                {"name": "emp_id", "type": "number"},
                                {"name": "emp_name", "type": "string"},
                                {"name": "manager", "type": "boolean"}
                            ],
                            "min": 2,
                            "max": 5
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_7 = client.get(format!("{}/nested", pact_7.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_7.status().is_success());
    
    let body_7 = response_7.json::<serde_json::Value>().await?;
    
    // Verify departments array
    assert!(body_7["departments"].is_array());
    let departments = body_7["departments"].as_array().unwrap();
    assert!(departments.len() >= 1 && departments.len() <= 2);
    for dept in departments {
        assert!(dept["dept_id"].is_number());
        assert!(dept["dept_name"].is_string());
    }
    
    // Verify employees array
    assert!(body_7["employees"].is_array());
    let employees = body_7["employees"].as_array().unwrap();
    assert!(employees.len() >= 2 && employees.len() <= 5);
    for emp in employees {
        assert!(emp["emp_id"].is_number());
        assert!(emp["emp_name"].is_string());
        assert!(emp["manager"].is_boolean());
    }
    
    println!("✓ Test 7 passed: Nested array structure");
    
    println!("\n=== All nested tests passed! ===");
    Ok(())
}

/// Test for array generator with complex regex patterns
#[tokio::test]
async fn test_array_generator_complex_regex() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 8: Complex regex patterns ===");
    let mut pact_builder_8 = PactBuilderAsync::new_v4("E2E_Consumer_ComplexRegex", "E2E_Provider_ComplexRegex");
    pact_builder_8.using_plugin("array-generator", None).await;
    
    let pact_8 = pact_builder_8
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
    
    let response_8 = client.get(format!("{}/complex", pact_8.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_8.status().is_success());
    
    let body_8 = response_8.json::<serde_json::Value>().await?;
    let items = body_8["items"].as_array().unwrap();
    assert!(items.len() >= 3 && items.len() <= 5);
    
    let valid_statuses = vec!["pending", "approved", "rejected", "cancelled", "completed"];
    for item in items {
        let status = item["status"].as_str().unwrap();
        assert!(valid_statuses.contains(&status), "status should be one of the valid values");
    }
    
    println!("✓ Test 8 passed: Complex regex patterns");
    
    println!("\n=== All complex regex tests passed! ===");
    Ok(())
}

/// Test for array generator with large arrays
#[tokio::test]
async fn test_array_generator_large() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 9: Large array generation ===");
    let mut pact_builder_9 = PactBuilderAsync::new_v4("E2E_Consumer_Large", "E2E_Provider_Large");
    pact_builder_9.using_plugin("array-generator", None).await;
    
    let pact_9 = pact_builder_9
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
    
    let response_9 = client.get(format!("{}/large", pact_9.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_9.status().is_success());
    
    let body_9 = response_9.json::<serde_json::Value>().await?;
    let items = body_9["items"].as_array().unwrap();
    assert!(items.len() >= 10 && items.len() <= 20, "Should have 10-20 items");
    
    for item in items {
        assert!(item["id"].is_number(), "id should be number");
        assert!(item["description"].is_string(), "description should be string");
    }
    
    println!("✓ Test 9 passed: Large array generation");
    
    println!("\n=== All large array tests passed! ===");
    Ok(())
}

/// Test for array generator with mixed field types
#[tokio::test]
async fn test_array_generator_mixed() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 10: Mixed field types ===");
    let mut pact_builder_10 = PactBuilderAsync::new_v4("E2E_Consumer_Mixed", "E2E_Provider_Mixed");
    pact_builder_10.using_plugin("array-generator", None).await;
    
    let pact_10 = pact_builder_10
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
    
    let response_10 = client.get(format!("{}/mixed", pact_10.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_10.status().is_success());
    
    let body_10 = response_10.json::<serde_json::Value>().await?;
    let data = body_10["data"].as_array().unwrap();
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
    
    println!("✓ Test 10 passed: Mixed field types");
    
    println!("\n=== All mixed field tests passed! ===");
    Ok(())
}

/// Test for array generator with deeply nested structures
#[tokio::test]
async fn test_array_generator_deep_nested() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 11: Deeply nested structure ===");
    let mut pact_builder_11 = PactBuilderAsync::new_v4("E2E_Consumer_DeepNested", "E2E_Provider_DeepNested");
    pact_builder_11.using_plugin("array-generator", None).await;
    
    let pact_11 = pact_builder_11
        .interaction(
            "a request for deeply nested data",
            "core/interaction/http",
            |mut i| async move {
                i.given("deeply nested data exists");
                i.request.get().path("/deep");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "response": {
                                "metadata": {
                                    "total": 10,
                                    "page": 1,
                                    "totalPages": 2
                                },
                                "results": [
                                    {"name": "id", "type": "number"},
                                    {"name": "title", "type": "string"}
                                ],
                                "min": 1,
                                "max": 3,
                                "relatedItems": [
                                    {"name": "relatedId", "type": "number"},
                                    {"name": "relatedTitle", "type": "string"}
                                ],
                                "min": 0,
                                "max": 2
                            }
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_11 = client.get(format!("{}/deep", pact_11.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_11.status().is_success());
    
    let body_11 = response_11.json::<serde_json::Value>().await?;
    let response = body_11["response"].as_object().unwrap();
    
    // Verify metadata
    assert!(response["metadata"].is_object());
    let metadata = response["metadata"].as_object().unwrap();
    assert!(metadata["total"].is_number());
    assert!(metadata["page"].is_number());
    assert!(metadata["totalPages"].is_number());
    
    // Verify results array
    assert!(response["results"].is_array());
    let results = response["results"].as_array().unwrap();
    assert!(results.len() >= 1 && results.len() <= 3);
    for result in results {
        assert!(result["id"].is_number());
        assert!(result["title"].is_string());
    }
    
    // Verify relatedItems array (can be empty)
    assert!(response["relatedItems"].is_array());
    let related = response["relatedItems"].as_array().unwrap();
    assert!(related.len() <= 2);
    for item in related {
        assert!(item["relatedId"].is_number());
        assert!(item["relatedTitle"].is_string());
    }
    
    println!("✓ Test 11 passed: Deeply nested structure with multiple arrays");
    
    println!("\n=== All deep nested tests passed! ===");
    Ok(())
}

/// Test for array generator with multiple arrays in same response
#[tokio::test]
async fn test_array_generator_multiple_arrays() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 12: Multiple arrays in same response ===");
    let mut pact_builder_12 = PactBuilderAsync::new_v4("E2E_Consumer_MultipleArrays", "E2E_Provider_MultipleArrays");
    pact_builder_12.using_plugin("array-generator", None).await;
    
    let pact_12 = pact_builder_12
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
    
    let response_12 = client.get(format!("{}/multiple", pact_12.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_12.status().is_success());
    
    let body_12 = response_12.json::<serde_json::Value>().await?;
    
    // Verify users array
    let users = body_12["users"].as_array().unwrap();
    assert!(users.len() >= 1 && users.len() <= 3);
    for user in users {
        assert!(user["user_id"].is_number());
        assert!(user["username"].is_string());
    }
    
    // Verify roles array
    let roles = body_12["roles"].as_array().unwrap();
    assert!(roles.len() >= 2 && roles.len() <= 5);
    for role in roles {
        assert!(role["role_name"].is_string());
    }
    
    // Verify permissions array
    let permissions = body_12["permissions"].as_array().unwrap();
    assert!(permissions.len() <= 3);
    for perm in permissions {
        let permission = perm["permission"].as_str().unwrap();
        assert!(permission == "read" || permission == "write" || permission == "execute");
    }
    
    println!("✓ Test 12 passed: Multiple arrays in same response");
    
    println!("\n=== All multiple arrays tests passed! ===");
    Ok(())
}

/// Test for array generator with very large min/max range
#[tokio::test]
async fn test_array_generator_large_range() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 13: Very large array range ===");
    let mut pact_builder_13 = PactBuilderAsync::new_v4("E2E_Consumer_LargeRange", "E2E_Provider_LargeRange");
    pact_builder_13.using_plugin("array-generator", None).await;
    
    let pact_13 = pact_builder_13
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
    
    let response_13 = client.get(format!("{}/huge", pact_13.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_13.status().is_success());
    
    let body_13 = response_13.json::<serde_json::Value>().await?;
    let items = body_13["items"].as_array().unwrap();
    assert!(items.len() >= 50 && items.len() <= 100, "Should have 50-100 items");
    
    for item in items {
        assert!(item["id"].is_number(), "id should be number");
        assert!(item["value"].is_string(), "value should be string");
    }
    
    println!("✓ Test 13 passed: Very large array range");
    
    println!("\n=== All large range tests passed! ===");
    Ok(())
}

/// Test for array generator with many fields (stress test)
#[tokio::test]
async fn test_array_generator_many_fields() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();
    
    println!("\n=== Test 14: Many fields stress test ===");
    let mut pact_builder_14 = PactBuilderAsync::new_v4("E2E_Consumer_ManyFields", "E2E_Provider_ManyFields");
    pact_builder_14.using_plugin("array-generator", None).await;
    
    let pact_14 = pact_builder_14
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
    
    let response_14 = client.get(format!("{}/manyfields", pact_14.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_14.status().is_success());
    
    let body_14 = response_14.json::<serde_json::Value>().await?;
    let data = body_14["data"].as_array().unwrap();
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
    
    println!("✓ Test 14 passed: Many fields stress test");
    
    println!("\n=== All many fields tests passed! ===");
    Ok(())
}
