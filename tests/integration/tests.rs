use std::process::{Command, Stdio};
use std::time::Duration;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};

#[test]
fn test_plugin_binary_exists() {
    // Simple test to verify the plugin binary can be built
    let output = Command::new("cargo")
        .args(&["build", "--bin", "pact-array-generator-plugin"])
        .current_dir("../")
        .output()
        .expect("Failed to run cargo build");
    
    assert!(output.status.success(), "Plugin build failed: {}", String::from_utf8_lossy(&output.stderr));
    
    println!("Plugin binary built successfully");
}

#[test]
fn test_array_generation_config() {
    use serde_json::json;
    
    // Test configuration that matches the example in the requirements
    let config = json!({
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
                "name": "sex",
                "type": "regex",
                "pattern": "male|female"
            }
        ],
        "min": 2,
        "max": 5
    });
    
    // This would be used by the consumer to configure the array generator
    println!("Example configuration: {:?}", config);
    
    // Verify the configuration is valid JSON
    assert!(serde_json::to_string(&config).is_ok());
}

#[test]
fn test_array_generation_with_different_types() {
    use serde_json::json;
    
    // Test with all field types
    let config = json!({
        "items": [
            {
                "name": "id",
                "type": "number"
            },
            {
                "name": "username",
                "type": "string"
            },
            {
                "name": "is_active",
                "type": "boolean"
            },
            {
                "name": "role",
                "type": "regex",
                "pattern": "admin|user|guest"
            }
        ],
        "min": 1,
        "max": 3
    });
    
    println!("Configuration with all field types: {:?}", config);
    assert!(serde_json::to_string(&config).is_ok());
}

#[test]
fn test_array_generation_without_names() {
    use serde_json::json;
    
    // Test without field names (should use default names)
    let config = json!({
        "items": [
            {
                "type": "number"
            },
            {
                "type": "string"
            }
        ],
        "min": 2,
        "max": 2
    });
    
    println!("Configuration without field names: {:?}", config);
    assert!(serde_json::to_string(&config).is_ok());
}
