use serde::{Deserialize, Serialize};
use rand::Rng;
use anyhow::Result;
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
enum FieldType {
    #[serde(rename = "number")]
    Number,
    #[serde(rename = "string")]
    String,
    #[serde(rename = "regex")]
    Regex { pattern: String },
    #[serde(rename = "boolean")]
    Boolean,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ArrayItemDefinition {
    #[serde(flatten)]
    field_type: FieldType,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ArrayGeneratorConfig {
    items: Vec<ArrayItemDefinition>,
    min: usize,
    max: usize,
}

pub fn generate_array(config: &ArrayGeneratorConfig) -> Result<Value> {
    // Validate configuration
    if config.min > config.max {
        return Err(anyhow::anyhow!(
            "Invalid configuration: min ({}) cannot be greater than max ({})",
            config.min,
            config.max
        ));
    }
    
    let mut rng = rand::thread_rng();
    let item_count = if config.min == config.max {
        config.min
    } else {
        rng.gen_range(config.min..=config.max)
    };
    
    let mut array = Vec::new();
    
    // Handle empty array case
    if item_count == 0 {
        return Ok(Value::Array(array));
    }
    
    for _ in 0..item_count {
        let mut item = serde_json::Map::new();
        
        for field_def in config.items.iter() {
            let field_name = field_def.name.clone()
                .unwrap_or_else(|| format!("field_{}", item.len()));
            
            let value = match &field_def.field_type {
                FieldType::Number => Value::Number(serde_json::Number::from(rng.gen_range(1..=100))),
                FieldType::String => Value::String(format!("value_{}", rng.gen_range(1..=1000))),
                FieldType::Regex { pattern } => {
                    let possible_values: Vec<&str> = pattern.split('|').collect();
                    if possible_values.len() > 1 {
                        let chosen = possible_values[rng.gen_range(0..possible_values.len())];
                        Value::String(chosen.to_string())
                    } else if !pattern.is_empty() {
                        // If no pipe separator but pattern is not empty, use the pattern as-is
                        Value::String(pattern.clone())
                    } else {
                        // Empty pattern - use default
                        Value::String("match".to_string())
                    }
                }
                FieldType::Boolean => Value::Bool(rng.gen_bool(0.5)),
            };
            
            item.insert(field_name, value);
        }
        
        array.push(Value::Object(item));
    }
    
    Ok(Value::Array(array))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_generate_array() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("age".to_string()),
                    field_type: FieldType::Number,
                },
                ArrayItemDefinition {
                    name: Some("name".to_string()),
                    field_type: FieldType::String,
                },
                ArrayItemDefinition {
                    name: Some("sex".to_string()),
                    field_type: FieldType::Regex {
                        pattern: "male|female".to_string(),
                    },
                },
            ],
            min: 2,
            max: 5,
        };
        
        let result = generate_array(&config).unwrap();
        assert!(result.is_array());
        let array = result.as_array().unwrap();
        assert!(array.len() >= 2 && array.len() <= 5);
        
        for item in array {
            assert!(item.is_object());
            let obj = item.as_object().unwrap();
            assert_eq!(obj.len(), 3);
            
            // Check age is number
            assert!(obj["age"].is_number());
            
            // Check name is string
            assert!(obj["name"].is_string());
            
            // Check sex is either "male" or "female"
            let sex = obj["sex"].as_str().unwrap();
            assert!(sex == "male" || sex == "female");
        }
    }
    
    #[test]
    fn test_generate_array_with_default_field_names() {
        let config = ArrayGeneratorConfig {
            items: vec![
                 ArrayItemDefinition {
                     name: None,
                     field_type: FieldType::Number,
                 },
                 ArrayItemDefinition {
                     name: None,
                     field_type: FieldType::String,
                 },
            ],
            min: 1,
            max: 1,
        };
        
        let result = generate_array(&config).unwrap();
        assert!(result.is_array());
        let array = result.as_array().unwrap();
        assert_eq!(array.len(), 1);
        
        let item = array[0].as_object().unwrap();
        assert_eq!(item.len(), 2);
        assert!(item["field_0"].is_number());
        assert!(item["field_1"].is_string());
    }
    
    #[test]
    fn test_generate_array_with_boolean() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("active".to_string()),
                    field_type: FieldType::Boolean,
                },
            ],
            min: 3,
            max: 3,
        };
        
        let result = generate_array(&config).unwrap();
        let array = result.as_array().unwrap();
        assert_eq!(array.len(), 3);
        
        for item in array {
            let obj = item.as_object().unwrap();
            assert!(obj["active"].is_boolean());
        }
    }
    
    #[test]
    fn test_generate_empty_array() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("field".to_string()),
                    field_type: FieldType::String,
                },
            ],
            min: 0,
            max: 0,
        };
        
        let result = generate_array(&config).unwrap();
        let array = result.as_array().unwrap();
        assert_eq!(array.len(), 0);
    }
    
    #[test]
    fn test_invalid_config_min_greater_than_max() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("field".to_string()),
                    field_type: FieldType::String,
                },
            ],
            min: 5,
            max: 3,
        };
        
        let result = generate_array(&config);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_regex_with_single_value() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("status".to_string()),
                    field_type: FieldType::Regex {
                        pattern: "active".to_string(),
                    },
                },
            ],
            min: 1,
            max: 1,
        };
        
        let result = generate_array(&config).unwrap();
        let array = result.as_array().unwrap();
        assert_eq!(array.len(), 1);
        
        let item = array[0].as_object().unwrap();
        assert_eq!(item["status"].as_str().unwrap(), "active");
    }
    
    #[test]
    fn test_regex_with_empty_pattern() {
        let config = ArrayGeneratorConfig {
            items: vec![
                ArrayItemDefinition {
                    name: Some("status".to_string()),
                    field_type: FieldType::Regex {
                        pattern: "".to_string(),
                    },
                },
            ],
            min: 1,
            max: 1,
        };
        
        let result = generate_array(&config).unwrap();
        let array = result.as_array().unwrap();
        assert_eq!(array.len(), 1);
        
        let item = array[0].as_object().unwrap();
        // Should default to "match" for empty pattern
        assert_eq!(item["status"].as_str().unwrap(), "match");
    }
}
