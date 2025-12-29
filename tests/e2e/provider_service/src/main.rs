use axum:: {
    routing::{get, post},
    Router,
    Json,
    http::StatusCode,
};
use serde_json::json;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Build our application with multiple routes
    let app = Router::new()
        .route("/users", get(get_users))
        .route("/products", post(post_products))
        .route("/orders", get(get_orders))
        .route("/empty", get(get_empty))
        .route("/nested", get(get_nested));

    // Bind to port 0 to get a random available port
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    
    println!("Provider service running on {}", addr);
    
    // Start the server
    axum::serve(
        listener,
        app.into_make_service(),
    )
    .await?;

    Ok(())
}

async fn get_users() -> Result<Json<serde_json::Value>, StatusCode> {
    // Return a response with 3 users (within the 2-4 range expected by the pact)
    let response = json!({
        "users": [
            {
                "age": 25,
                "name": "John Doe",
                "active": true
            },
            {
                "age": 30,
                "name": "Jane Smith",
                "active": false
            },
            {
                "age": 35,
                "name": "Bob Johnson",
                "active": true
            }
        ]
    });
    
    Ok(Json(response))
}

async fn post_products() -> Result<Json<serde_json::Value>, StatusCode> {
    // Return a response with 2 products (within the 1-3 range expected by the pact)
    let response = json!({
        "products": [
            {
                "id": 101,
                "title": "Laptop",
                "category": "electronics",
                "in_stock": true
            },
            {
                "id": 102,
                "title": "Smartphone",
                "category": "electronics",
                "in_stock": true
            }
        ]
    });
    
    Ok(Json(response))
}

async fn get_orders() -> Result<Json<serde_json::Value>, StatusCode> {
    // Return a response with 1 order (within the 1-2 range expected by the pact)
    let response = json!({
        "orders": [
            {
                "order_id": 501,
                "amount": 99.99,
                "status": "completed"
            }
        ]
    });
    
    Ok(Json(response))
}

async fn get_empty() -> Result<Json<serde_json::Value>, StatusCode> {
    // Return an empty array
    let response = json!({
        "results": []
    });
    
    Ok(Json(response))
}

async fn get_nested() -> Result<Json<serde_json::Value>, StatusCode> {
    // Return a response with nested arrays
    let response = json!({
        "departments": [
            {
                "dept_id": 1,
                "dept_name": "Engineering"
            }
        ],
        "employees": [
            {
                "emp_id": 1001,
                "emp_name": "Alice Johnson",
                "manager": true
            },
            {
                "emp_id": 1002,
                "emp_name": "Bob Smith",
                "manager": false
            },
            {
                "emp_id": 1003,
                "emp_name": "Charlie Brown",
                "manager": false
            }
        ]
    });
    
    Ok(Json(response))
}
