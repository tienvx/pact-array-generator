use std::io::{self, Write};
use std::net::SocketAddr;

use env_logger::Env;
use log::debug;
use maplit::hashmap;
use serde_json::Value;
use tokio::net::{TcpListener, TcpStream};
use tonic::{transport::Server, Response};
use uuid::Uuid;

// Helper function to convert prost_types::Value to serde_json::Value
#[allow(clippy::result_large_err)]
fn prost_value_to_json_value(value: &prost_types::Value) -> Result<Value, tonic::Status> {
    match value {
        prost_types::Value {
            kind: Some(prost_types::value::Kind::NullValue(_)),
        } => Ok(Value::Null),
        prost_types::Value {
            kind: Some(prost_types::value::Kind::NumberValue(n)),
        } => {
            if n.fract() == 0.0 {
                Ok(Value::Number(serde_json::Number::from(*n as i64)))
            } else {
                Ok(Value::Number(serde_json::Number::from_f64(*n).unwrap()))
            }
        }
        prost_types::Value {
            kind: Some(prost_types::value::Kind::StringValue(s)),
        } => Ok(Value::String(s.clone())),
        prost_types::Value {
            kind: Some(prost_types::value::Kind::BoolValue(b)),
        } => Ok(Value::Bool(*b)),
        prost_types::Value {
            kind: Some(prost_types::value::Kind::ListValue(list)),
        } => {
            let mut arr = Vec::new();
            for item in list.values.iter() {
                arr.push(prost_value_to_json_value(item)?);
            }
            Ok(Value::Array(arr))
        }
        prost_types::Value {
            kind: Some(prost_types::value::Kind::StructValue(s)),
        } => {
            let mut map = serde_json::Map::new();
            for (key, value) in s.fields.iter() {
                map.insert(key.clone(), prost_value_to_json_value(value)?);
            }
            Ok(Value::Object(map))
        }
        prost_types::Value { kind: None } => Ok(Value::Null),
    }
}

// Helper function to convert prost_types::Struct to serde_json::Value
#[allow(clippy::result_large_err)]
fn prost_struct_to_json_value(struct_value: &prost_types::Struct) -> Result<Value, tonic::Status> {
    let mut map = serde_json::Map::new();
    for (key, value) in struct_value.fields.iter() {
        map.insert(key.clone(), prost_value_to_json_value(value)?);
    }
    Ok(Value::Object(map))
}

use crate::array_generator::{generate_array, ArrayGeneratorConfig};
use crate::proto::body::ContentTypeHint;
use crate::proto::catalogue_entry::EntryType;
use crate::proto::pact_plugin_server::{PactPlugin, PactPluginServer};

mod array_generator;
mod proto;

#[derive(Debug, Default)]
pub struct ArrayGeneratorPactPlugin {}

#[tonic::async_trait]
impl PactPlugin for ArrayGeneratorPactPlugin {
    async fn init_plugin(
        &self,
        request: tonic::Request<proto::InitPluginRequest>,
    ) -> Result<tonic::Response<proto::InitPluginResponse>, tonic::Status> {
        let message = request.get_ref();
        debug!(
            "Init request from {}/{}",
            message.implementation, message.version
        );
        Ok(Response::new(proto::InitPluginResponse {
            catalogue: vec![
                proto::CatalogueEntry {
                    r#type: EntryType::ContentGenerator as i32,
                    key: "array-generator".to_string(),
                    values: hashmap! {
                        "content-types".to_string() => "application/json".to_string()
                    },
                },
                proto::CatalogueEntry {
                    r#type: EntryType::ContentMatcher as i32,
                    key: "array-generator".to_string(),
                    values: hashmap! {
                        "content-types".to_string() => "application/json".to_string()
                    },
                },
            ],
        }))
    }

    async fn update_catalogue(
        &self,
        _request: tonic::Request<proto::Catalogue>,
    ) -> Result<tonic::Response<()>, tonic::Status> {
        debug!("Update catalogue request, ignoring");
        Ok(Response::new(()))
    }

    async fn compare_contents(
        &self,
        _request: tonic::Request<proto::CompareContentsRequest>,
    ) -> Result<tonic::Response<proto::CompareContentsResponse>, tonic::Status> {
        // Array generator doesn't support comparison
        Ok(Response::new(proto::CompareContentsResponse {
            error: String::default(),
            type_mismatch: None,
            results: hashmap! {},
        }))
    }

    async fn configure_interaction(
        &self,
        request: tonic::Request<proto::ConfigureInteractionRequest>,
    ) -> Result<tonic::Response<proto::ConfigureInteractionResponse>, tonic::Status> {
        debug!("Received configure_interaction request");

        let request = request.get_ref();
        debug!("Content type: {}", request.content_type);
        
        // Parse the configuration
        let config_value = if let Some(config_data) = &request.contents_config {
            debug!("Config data: {:?}", config_data);
            let json_value = prost_struct_to_json_value(config_data)?;
            debug!("Parsed config: {:?}", json_value);
            json_value
        } else {
            debug!("No config data provided");
            Value::Object(serde_json::Map::new())
        };
        let config: ArrayGeneratorConfig = serde_json::from_value(config_value).map_err(|e| {
            tonic::Status::aborted(format!("Invalid array generator configuration: {}", e))
        })?;

        // Generate the array
        let generated_array = generate_array(&config)
            .map_err(|e| tonic::Status::aborted(format!("Failed to generate array: {}", e)))?;

        let array_json = generated_array.to_string();
        debug!("Generated array: {}", array_json);

        // Store the original config data for plugin configuration
        let config_struct_proto = request.contents_config.clone().unwrap_or_default();

        Ok(Response::new(proto::ConfigureInteractionResponse {
            error: String::default(),
            interaction: vec![proto::InteractionResponse {
                contents: Some(proto::Body {
                    content_type: "application/json".to_string(),
                    content: Some(array_json.as_bytes().to_vec()),
                    content_type_hint: ContentTypeHint::Default as i32,
                }),
                rules: hashmap! {},
                generators: hashmap! {},
                message_metadata: None,
                plugin_configuration: None,
                interaction_markup: format!("Generated array with {} items", array_json.len()),
                interaction_markup_type: 0,
                part_name: "body".to_string(),
                metadata_rules: hashmap! {},
                metadata_generators: hashmap! {},
            }],
            plugin_configuration: Some(proto::PluginConfiguration {
                interaction_configuration: Some(config_struct_proto),
                pact_configuration: None,
            }),
        }))
    }

    async fn generate_content(
        &self,
        request: tonic::Request<proto::GenerateContentRequest>,
    ) -> Result<tonic::Response<proto::GenerateContentResponse>, tonic::Status> {
        debug!("Received generate_content request");

        let request = request.get_ref();
        debug!("GenerateContentRequest: {:?}", request);

        // Check if there's a plugin configuration with array definition
        if let Some(plugin_config) = &request.plugin_configuration {
            debug!("Plugin configuration: {:?}", plugin_config);
            if let Some(config_data) = plugin_config.interaction_configuration.as_ref() {
                debug!("Interaction configuration: {:?}", config_data);
                let config_value = prost_struct_to_json_value(config_data)?;
                debug!("Parsed config: {:?}", config_value);
                let config: ArrayGeneratorConfig =
                    serde_json::from_value(config_value).map_err(|e| {
                        tonic::Status::aborted(format!(
                            "Invalid array generator configuration: {}",
                            e
                        ))
                    })?;

                let generated_array = generate_array(&config).map_err(|e| {
                    tonic::Status::aborted(format!("Failed to generate array: {}", e))
                })?;

                let array_json = generated_array.to_string();
                debug!("Generated array: {}", array_json);

                return Ok(Response::new(proto::GenerateContentResponse {
                    contents: Some(proto::Body {
                        content_type: "application/json".to_string(),
                        content: Some(array_json.as_bytes().to_vec()),
                        content_type_hint: ContentTypeHint::Default as i32,
                    }),
                }));
            }
        }

        debug!("No plugin configuration found, returning empty array");
        // Fallback: return empty array
        Ok(Response::new(proto::GenerateContentResponse {
            contents: Some(proto::Body {
                content_type: "application/json".to_string(),
                content: Some("[]".as_bytes().to_vec()),
                content_type_hint: ContentTypeHint::Default as i32,
            }),
        }))
    }

    async fn start_mock_server(
        &self,
        _request: tonic::Request<proto::StartMockServerRequest>,
    ) -> Result<tonic::Response<proto::StartMockServerResponse>, tonic::Status> {
        // Array generator doesn't support mock servers
        Ok(Response::new(proto::StartMockServerResponse {
            response: Some(proto::start_mock_server_response::Response::Error(
                "Array generator plugin does not support mock servers".to_string(),
            )),
        }))
    }

    async fn shutdown_mock_server(
        &self,
        _request: tonic::Request<proto::ShutdownMockServerRequest>,
    ) -> Result<tonic::Response<proto::ShutdownMockServerResponse>, tonic::Status> {
        // Array generator doesn't support mock servers
        Ok(Response::new(proto::ShutdownMockServerResponse {
            ok: false,
            results: vec![],
        }))
    }

    async fn get_mock_server_results(
        &self,
        _request: tonic::Request<proto::MockServerRequest>,
    ) -> Result<tonic::Response<proto::MockServerResults>, tonic::Status> {
        // Array generator doesn't support mock servers
        Ok(Response::new(proto::MockServerResults {
            ok: false,
            results: vec![],
        }))
    }

    async fn prepare_interaction_for_verification(
        &self,
        _request: tonic::Request<proto::VerificationPreparationRequest>,
    ) -> Result<tonic::Response<proto::VerificationPreparationResponse>, tonic::Status> {
        // Array generator doesn't support verification preparation
        Ok(Response::new(proto::VerificationPreparationResponse {
            response: Some(proto::verification_preparation_response::Response::Error(
                "Array generator plugin does not support verification preparation".to_string(),
            )),
        }))
    }

    async fn verify_interaction(
        &self,
        _request: tonic::Request<proto::VerifyInteractionRequest>,
    ) -> Result<tonic::Response<proto::VerifyInteractionResponse>, tonic::Status> {
        // Array generator doesn't support interaction verification
        Ok(Response::new(proto::VerifyInteractionResponse {
            response: Some(proto::verify_interaction_response::Response::Error(
                "Array generator plugin does not support interaction verification".to_string(),
            )),
        }))
    }
}

struct TcpIncoming {
    inner: TcpListener,
}

impl futures::Stream for TcpIncoming {
    type Item = Result<TcpStream, std::io::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::pin::Pin::new(&mut self.inner)
            .poll_accept(cx)
            .map_ok(|(stream, _)| stream)
            .map(Some)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = Env::new().filter("LOG_LEVEL");
    env_logger::init_from_env(env);

    let addr: SocketAddr = "0.0.0.0:0".parse()?;
    let listener = TcpListener::bind(addr).await?;
    let address = listener.local_addr()?;

    let server_key = Uuid::new_v4().to_string();
    println!(
        "{{\"port\":{}, \"serverKey\":\"{}\"}}",
        address.port(),
        server_key
    );
    let _ = io::stdout().flush();

    let plugin = ArrayGeneratorPactPlugin::default();
    Server::builder()
        .add_service(PactPluginServer::new(plugin))
        .serve_with_incoming(TcpIncoming { inner: listener })
        .await?;

    Ok(())
}
