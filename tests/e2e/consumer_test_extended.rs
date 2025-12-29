use pact_consumer::prelude::*;
use pact_models::content_types::ContentType;
use serde_json::json;
use std::env;

#[tokio::test]
async fn test_consumer_with_array_generator_basic() -> Result<(), Box<dyn std::error::Error>> {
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
                            "users": [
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
        .get(pact.url())
        .send()
        .await?;
    
    assert!(response.status().is_success());
    
    let body = response.json::<serde_json::Value>().await?;
    println!("Response body: {}", body);
    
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

#[tokio::test]
async fn test_consumer_with_array_generator_post() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);

    // Create a new V4 Pact
    let mut pact_builder = PactBuilderAsync::new_v4("E2E_Consumer_Post", "E2E_Provider_Post");

    // Use the array generator plugin
    pact_builder.using_plugin("array-generator", None).await;

    // Add POST interaction with array generator
    let pact = pact_builder
        .interaction(
            "a POST request for products",
            "core/interaction/http",
            |mut i| async move {
                i.given("products exist in the database");
                
                i.request
                    .post()
                    .path("/products")
                    .header("Content-Type", "application/json");
                
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "products": [
                                {
                                    "name": "id",
                                    "type": "number"
                                },
                                {
                                    "name": "title",
                                    "type": "string"
                                },
                                {
                                    "name": "category",
                                    "type": "regex",
                                    "pattern": "electronics|books|clothing"
                                },
                                {
                                    "name": "in_stock",
                                    "type": "boolean"
                                }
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

    // Make a POST request to the mock server
    let client = reqwest::Client::new();
    let response = client
        .post(pact.url())
        .header("Content-Type", "application/json")
        .json(&json!({"filter": "active"}))
        .send()
        .await?;
    
    assert!(response.status().is_success());
    
    let body = response.json::<serde_json::Value>().await?;
    println!("POST Response body: {}", body);
    
    // Verify the response structure
    assert!(body["products"].is_array());
    let products = body["products"].as_array().unwrap();
    
    // Should have between 1 and 3 products
    assert!(products.len() >= 1 && products.len() <= 3);
    
    // Each product should have the expected fields
    for product in products {
        assert!(product["id"].is_number());
        assert!(product["title"].is_string());
        assert!(product["category"].is_string());
        let category = product["category"].as_str().unwrap();
        assert!(category == "electronics" || category == "books" || category == "clothing");
        assert!(product["in_stock"].is_boolean());
    }
    
    Ok(())
}

#[tokio::test]
async fn test_consumer_with_array_generator_multiple_interactions() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);

    // Create a new V4 Pact
    let mut pact_builder = PactBuilderAsync::new_v4("E2E_Consumer_Multi", "E2E_Provider_Multi");

    // Use the array generator plugin
    pact_builder.using_plugin("array-generator", None).await;

    // Add first interaction - GET users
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
                            "users": [
                                {
                                    "name": "id",
                                    "type": "number"
                                },
                                {
                                    "name": "name",
                                    "type": "string"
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
        .interaction(
            "a request for orders",
            "core/interaction/http",
            |mut i| async move {
                i.given("orders exist in the database");
                
                i.request
                    .get()
                    .path("/orders");
                
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "orders": [
                                {
                                    "name": "order_id",
                                    "type": "number"
                                },
                                {
                                    "name": "amount",
                                    "type": "number"
                                },
                                {
                                    "name": "status",
                                    "type": "regex",
                                    "pattern": "pending|completed|cancelled"
                                }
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

    // Test first interaction - GET /users
    let client = reqwest::Client::new();
    let users_response = client
        .get(format!("{}{}", pact.url(), "/users"))
        .send()
        .await?;
    
    assert!(users_response.status().is_success());
    let users_body = users_response.json::<serde_json::Value>().await?;
    assert!(users_body["users"].is_array());
    let users = users_body["users"].as_array().unwrap();
    assert!(users.len() >= 2 && users.len() <= 4);
    
    // Test second interaction - GET /orders
    let orders_response = client
        .get(format!("{}{}", pact.url(), "/orders"))
        .send()
        .await?;
    
    assert!(orders_response.status().is_success());
    let orders_body = orders_response.json::<serde_json::Value>().await?;
    assert!(orders_body["orders"].is_array());
    let orders = orders_body["orders"].as_array().unwrap();
    assert!(orders.len() >= 1 && orders.len() <= 2);
    
    Ok(())
}

#[tokio::test]
async fn test_consumer_with_array_generator_empty_array() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);

    // Create a new V4 Pact
    let mut pact_builder = PactBuilderAsync::new_v4("E2E_Consumer_Empty", "E2E_Provider_Empty");

    // Use the array generator plugin
    pact_builder.using_plugin("array-generator", None).await;

    // Add interaction with empty array
    let pact = pact_builder
        .interaction(
            "a request for empty results",
            "core/interaction/http",
            |mut i| async move {
                i.given("no results found");
                
                i.request
                    .get()
                    .path("/empty");
                
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "results": [
                                {
                                    "name": "id",
                                    "type": "number"
                                }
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

    // Make a request to the mock server
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}{}", pact.url(), "/empty"))
        .send()
        .await?;
    
    assert!(response.status().is_success());
    
    let body = response.json::<serde_json::Value>().await?;
    println!("Empty array response: {}", body);
    
    // Verify the response structure
    assert!(body["results"].is_array());
    let results = body["results"].as_array().unwrap();
    
    // Should have exactly 0 results
    assert_eq!(results.len(), 0);
    
    Ok(())
}

#[tokio::test]
async fn test_consumer_with_array_generator_nested() -> Result<(), Box<dyn std::error::Error>> {
    // Set up the plugin directory
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", plugin_path);

    // Create a new V4 Pact
    let mut pact_builder = PactBuilderAsync::new_v4("E2E_Consumer_Nested", "E2E_Provider_Nested");

    // Use the array generator plugin
    pact_builder.using_plugin("array-generator", None).await;

    // Add interaction with nested array structure
    let pact = pact_builder
        .interaction(
            "a request for nested data",
            "core/interaction/http",
            |mut i| async move {
                i.given("nested data exists");
                
                i.request
                    .get()
                    .path("/nested");
                
                i.response
                    .ok()
                    .header("Content-Type", "application/json")
                    .contents(
                        ContentType::from("application/json"),
                        json!({
                            "departments": [
                                {
                                    "name": "dept_id",
                                    "type": "number"
                                },
                                {
                                    "name": "dept_name",
                                    "type": "string"
                                }
                            ],
                            "min": 1,
                            "max": 2,
                            "employees": [
                                {
                                    "name": "emp_id",
                                    "type": "number"
                                },
                                {
                                    "name": "emp_name",
                                    "type": "string"
                                },
                                {
                                    "name": "manager",
                                    "type": "boolean"
                                }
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

    // Make a request to the mock server
    let client = reqwest::Client::new();
    let response = client
        .get(format!("{}{}", pact.url(), "/nested"))
        .send()
        .await?;
    
    assert!(response.status().is_success());
    
    let body = response.json::<serde_json::Value>().await?;
    println!("Nested response: {}", body);
    
    // Verify departments array
    assert!(body["departments"].is_array());
    let departments = body["departments"].as_array().unwrap();
    assert!(departments.len() >= 1 && departments.len() <= 2);
    for dept in departments {
        assert!(dept["dept_id"].is_number());
        assert!(dept["dept_name"].is_string());
    }
    
    // Verify employees array
    assert!(body["employees"].is_array());
    let employees = body["employees"].as_array().unwrap();
    assert!(employees.len() >= 2 && employees.len() <= 5);
    for emp in employees {
        assert!(emp["emp_id"].is_number());
        assert!(emp["emp_name"].is_string());
        assert!(emp["manager"].is_boolean());
    }
    
    Ok(())
}
