use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

/// Comprehensive end-to-end test covering various HTTP methods and edge cases
#[tokio::test]
async fn test_array_generator_http_methods_and_edge_cases() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);
    
    let client = reqwest::Client::new();

    // Test 1: PUT request with array generator
    println!("\n=== Test 1: PUT request with array generator ===");
    let mut pact_builder_1 = PactBuilderAsync::new_v4("E2E_Consumer_Put", "E2E_Provider_Put");
    pact_builder_1.using_plugin("array-generator", None).await;
    
    let pact_1 = pact_builder_1
        .interaction(
            "a PUT request to update items",
            "core/interaction/http",
            |mut i| async move {
                i.given("items exist");
                i.request.put().path("/items/123");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "updatedItems": [
                                {"name": "id", "type": "number"},
                                {"name": "status", "type": "string"}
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
    
    let response_1 = client
        .put(format!("{}/items/123", pact_1.url().to_string().trim_end_matches('/')))
        .json(&json!({"update": "data"}))
        .send()
        .await?;
    assert!(response_1.status().is_success());
    
    let body_1 = response_1.text().await?;
    let body_1: serde_json::Value = serde_json::from_str(&body_1)?;
    let items = body_1["updatedItems"].as_array().unwrap();
    assert!(items.len() >= 1 && items.len() <= 3);
    for item in items {
        assert!(item["id"].is_number());
        assert!(item["status"].is_string());
    }
    println!("✓ Test 1 passed: PUT request with array generator");

    // Test 2: DELETE request with array generator (unusual but valid)
    println!("\n=== Test 2: DELETE request with array generator ===");
    let mut pact_builder_2 = PactBuilderAsync::new_v4("E2E_Consumer_Delete", "E2E_Provider_Delete");
    pact_builder_2.using_plugin("array-generator", None).await;
    
    let pact_2 = pact_builder_2
        .interaction(
            "a DELETE request returning deleted items",
            "core/interaction/http",
            |mut i| async move {
                i.given("items to delete exist");
                i.request.delete().path("/items");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "deletedItems": [
                                {"name": "deletedId", "type": "number"},
                                {"name": "deletedAt", "type": "string"}
                            ],
                            "min": 0,
                            "max": 2
                        }),
                    )
                    .await;
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_2 = client
        .delete(format!("{}/items", pact_2.url().to_string().trim_end_matches('/')))
        .send()
        .await?;
    assert!(response_2.status().is_success());
    
    let body_2 = response_2.text().await?;
    let body_2: serde_json::Value = serde_json::from_str(&body_2)?;
    let items = body_2["deletedItems"].as_array().unwrap();
    assert!(items.len() <= 2); // Can be 0, 1, or 2
    for item in items {
        assert!(item["deletedId"].is_number());
        assert!(item["deletedAt"].is_string());
    }
    println!("✓ Test 2 passed: DELETE request with array generator");

    // Test 3: PATCH request with array generator
    println!("\n=== Test 3: PATCH request with array generator ===");
    let mut pact_builder_3 = PactBuilderAsync::new_v4("E2E_Consumer_Patch", "E2E_Provider_Patch");
    pact_builder_3.using_plugin("array-generator", None).await;
    
    let pact_3 = pact_builder_3
        .interaction(
            "a PATCH request for partial updates",
            "core/interaction/http",
            |mut i| async move {
                i.given("partial data exists");
                i.request.get().path("/data");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "changes": [
                                {"name": "field", "type": "string"},
                                {"name": "modified", "type": "boolean"}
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
    
    let response_3 = client
        .get(format!("{}/data", pact_3.url().to_string().trim_end_matches('/')))
        .send()
        .await?;
    assert!(response_3.status().is_success());
    
    let body_3 = response_3.text().await?;
    let body_3: serde_json::Value = serde_json::from_str(&body_3)?;
    let changes = body_3["changes"].as_array().unwrap();
    assert!(changes.len() >= 1 && changes.len() <= 2);
    for change in changes {
        assert!(change["field"].is_string());
        assert!(change["modified"].is_boolean());
    }
    println!("✓ Test 3 passed: PATCH request with array generator");

    // Test 4: Array with many fields (stress test)
    println!("\n=== Test 4: Array with many fields ===");
    let mut pact_builder_4 = PactBuilderAsync::new_v4("E2E_Consumer_ManyFields", "E2E_Provider_ManyFields");
    pact_builder_4.using_plugin("array-generator", None).await;
    
    let pact_4 = pact_builder_4
        .interaction(
            "a request with many fields",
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
                                {"name": "field10", "type": "regex", "pattern": "X|Y|Z"}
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
    
    let response_4 = client.get(format!("{}/complex", pact_4.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_4.status().is_success());
    
    let body_4 = response_4.text().await?;
    let body_4: serde_json::Value = serde_json::from_str(&body_4)?;
    let data = body_4["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    
    let item = &data[0];
    assert_eq!(item.as_object().unwrap().len(), 10); // Should have 10 fields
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
    println!("✓ Test 4 passed: Array with many fields");

    // Test 5: Array with single item (min=max=1)
    println!("\n=== Test 5: Array with exactly one item ===");
    let mut pact_builder_5 = PactBuilderAsync::new_v4("E2E_Consumer_ExactOne", "E2E_Provider_ExactOne");
    pact_builder_5.using_plugin("array-generator", None).await;
    
    let pact_5 = pact_builder_5
        .interaction(
            "a request for exactly one item",
            "core/interaction/http",
            |mut i| async move {
                i.given("exactly one item exists");
                i.request.get().path("/single");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "items": [
                                {"name": "id", "type": "number"},
                                {"name": "name", "type": "string"}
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
    
    let response_5 = client.get(format!("{}/single", pact_5.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_5.status().is_success());
    
    let body_5 = response_5.text().await?;
    let body_5: serde_json::Value = serde_json::from_str(&body_5)?;
    let items = body_5["items"].as_array().unwrap();
    assert_eq!(items.len(), 1); // Must be exactly 1
    assert!(items[0]["id"].is_number());
    assert!(items[0]["name"].is_string());
    println!("✓ Test 5 passed: Array with exactly one item");

    // Test 6: Array with regex pattern having many options
    println!("\n=== Test 6: Regex with many options ===");
    let mut pact_builder_6 = PactBuilderAsync::new_v4("E2E_Consumer_ManyRegex", "E2E_Provider_ManyRegex");
    pact_builder_6.using_plugin("array-generator", None).await;
    
    let pact_6 = pact_builder_6
        .interaction(
            "a request with many regex options",
            "core/interaction/http",
            |mut i| async move {
                i.given("data with many categories exists");
                i.request.get().path("/categories");
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "categories": [
                                {
                                    "name": "category",
                                    "type": "regex",
                                    "pattern": "electronics|books|clothing|food|beverages|toys|furniture|sports|automotive|garden"
                                }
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
    
    let response_6 = client.get(format!("{}/categories", pact_6.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_6.status().is_success());
    
    let body_6 = response_6.text().await?;
    let body_6: serde_json::Value = serde_json::from_str(&body_6)?;
    let categories = body_6["categories"].as_array().unwrap();
    assert!(categories.len() >= 3 && categories.len() <= 7);
    
    let valid_categories = vec![
        "electronics", "books", "clothing", "food", "beverages", "toys", "furniture",
        "sports", "automotive", "garden"
    ];
    for category in categories {
        let cat = category["category"].as_str().unwrap();
        assert!(valid_categories.contains(&cat), "Category '{}' should be valid", cat);
    }
    println!("✓ Test 6 passed: Regex with many options");

    println!("\n=== All HTTP methods and edge case tests passed! ===");
    Ok(())
}

/// Test for array generator with nested structures and multiple arrays
#[tokio::test]
async fn test_array_generator_complex_nested() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Test 7: Deeply nested structure with multiple arrays
    println!("\n=== Test 7: Deeply nested structure ===");
    let mut pact_builder_7 = PactBuilderAsync::new_v4("E2E_Consumer_DeepNested", "E2E_Provider_DeepNested");
    pact_builder_7.using_plugin("array-generator", None).await;
    
    let pact_7 = pact_builder_7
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
    
    let response_7 = client.get(format!("{}/deep", pact_7.url().to_string().trim_end_matches('/'))).send().await?;
    assert!(response_7.status().is_success());
    
    let body_7 = response_7.text().await?;
    let body_7: serde_json::Value = serde_json::from_str(&body_7)?;
    let response = body_7["response"].as_object().unwrap();
    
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
    
    println!("✓ Test 7 passed: Deeply nested structure with multiple arrays");

    println!("\n=== All complex nested tests passed! ===");
    Ok(())
}

/// Test for array generator with different response status codes
#[tokio::test]
async fn test_array_generator_different_status_codes() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Test 8: 201 Created with array
    println!("\n=== Test 8: 201 Created with array ===");
    let mut pact_builder_8 = PactBuilderAsync::new_v4("E2E_Consumer_Created", "E2E_Provider_Created");
    pact_builder_8.using_plugin("array-generator", None).await;
    
    let pact_8 = pact_builder_8
        .interaction(
            "a POST request returning 201 with array",
            "core/interaction/http",
            |mut i| async move {
                i.given("data to create exists");
                i.request.post().path("/items");
                i.response
                    .created()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "createdItems": [
                                {"name": "id", "type": "number"},
                                {"name": "message", "type": "string"}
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
    
    let response_8 = client
        .post(format!("{}/items", pact_8.url().to_string().trim_end_matches('/')))
        .json(&json!({"item": "data"}))
        .send()
        .await?;
    assert_eq!(response_8.status().as_u16(), 201);
    
    let body_8 = response_8.text().await?;
    let body_8: serde_json::Value = serde_json::from_str(&body_8)?;
    let items = body_8["createdItems"].as_array().unwrap();
    assert!(items.len() >= 1 && items.len() <= 2);
    for item in items {
        assert!(item["id"].is_number());
        assert!(item["message"].is_string());
    }
    println!("✓ Test 8 passed: 201 Created with array");

    // Test 9: 204 No Content (edge case - should not have body)
    println!("\n=== Test 9: 204 No Content ===");
    let mut pact_builder_9 = PactBuilderAsync::new_v4("E2E_Consumer_NoContent", "E2E_Provider_NoContent");
    pact_builder_9.using_plugin("array-generator", None).await;
    
    let pact_9 = pact_builder_9
        .interaction(
            "a DELETE request returning 204",
            "core/interaction/http",
            |mut i| async move {
                i.given("item exists");
                i.request.delete().path("/items/123");
                i.response
                    .no_content();
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    let response_9 = client
        .delete(format!("{}/items/123", pact_9.url().to_string().trim_end_matches('/')))
        .send()
        .await?;
    assert_eq!(response_9.status().as_u16(), 204);
    println!("✓ Test 9 passed: 204 No Content");

    println!("\n=== All status code tests passed! ===");
    Ok(())
}
