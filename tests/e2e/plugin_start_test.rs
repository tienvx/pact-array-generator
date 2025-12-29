use pact_consumer::prelude::*;
use std::env;

#[tokio::test]
async fn test_plugin_starts() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_path = env::current_dir()?;
    env::set_var("PACT_PLUGIN_DIR", &plugin_path);
    
    println!("Current directory: {:?}", plugin_path.display());
    println!("PACT_PLUGIN_DIR: {:?}", env::var("PACT_PLUGIN_DIR").unwrap());
    
    // Try to use the plugin
    let mut pact_builder = PactBuilderAsync::new_v4("Test_Consumer", "Test_Provider");
    println!("About to call using_plugin...");
    pact_builder.using_plugin("array-generator", None).await;
    println!("Plugin registered successfully!");
    
    // Start a mock server to see if the plugin is started
    let pact = pact_builder
        .interaction(
            "a test interaction",
            "core/interaction/http",
            |mut i| async move {
                i.given("test data exists");
                i.request.get().path("/test");
                i.response.ok().header("Content-Type", "application/json");
                i
            },
        )
        .await
        .start_mock_server(None, None);
    
    println!("Mock server started at: {}", pact.url());
    
    Ok(())
}
