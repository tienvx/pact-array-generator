use pact_models::prelude::*;
use std::process::{Command, Stdio};
use std::time::Duration;
use std::io::{Read};
use std::fs;

#[tokio::test]
async fn test_provider_with_array_generator() -> Result<(), Box<dyn std::error::Error>> {
    // First, run the consumer test to generate the pact file
    println!("Running consumer test to generate pact file...");
    let consumer_output = Command::new("cargo")
        .args(&["test", "--test", "consumer_test", "--", "--nocapture"])
        .current_dir("e2e")
        .output()?;
    
    if !consumer_output.status.success() {
        eprintln!("Consumer test failed: {}", String::from_utf8_lossy(&consumer_output.stderr));
        return Err("Consumer test failed".into());
    }
    
    println!("Consumer test completed successfully");

    // Find the pact file - it should be in the pacts directory
    // The pact file name follows the pattern: {consumer}-{provider}.json
    let pact_dir = "../pacts";
    let pact_files: Vec<_> = fs::read_dir(pact_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "json"))
        .collect();
    
    if pact_files.is_empty() {
        return Err("No pact file found in pacts directory".into());
    }
    
    let pact_path = pact_files[0].path();
    let pact_file = pact_path.to_str().ok_or("Invalid pact file path")?;
    println!("Found pact file: {}", pact_file);

    // Start the provider service in the background
    println!("Starting provider service...");
    let mut provider_process = Command::new("cargo")
        .args(&["run", "--manifest-path", "provider_service/Cargo.toml"])
        .current_dir("e2e")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Wait a bit for the service to start
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Get the port the provider is running on
    // The provider service prints its address to stdout
    let output = provider_process.stdout.as_mut().unwrap();
    let mut buffer = [0u8; 1024];
    let n = output.read(&mut buffer)?;
    let output_str = String::from_utf8_lossy(&buffer[..n]);
    
    // Parse the port from the output (format: "Provider service running on 127.0.0.1:PORT")
    let port = output_str
        .split(':')
        .last()
        .unwrap()
        .trim()
        .parse::<u16>()?;
    
    let provider_url = format!("http://127.0.0.1:{}", port);
    println!("Provider service running at: {}", provider_url);

    // Load the pact file
    let pact = Pact::load(pact_file).await?;

    // Verify the pact against the provider
    println!("Verifying pact against provider...");
    let verification_result = pact
        .verify_with_provider(
            provider_url.clone(),
            None,  // No provider states to set up
            None,  // No custom headers
            None,  // No query parameters
            None,  // No request filters
            None,  // No response filters
        )
        .await?;

    println!("Verification result: {:?}", verification_result);

    // Verify that all interactions passed
    assert!(verification_result.interactions_passed > 0, "No interactions passed");
    assert_eq!(verification_result.interactions_failed, 0, "Some interactions failed");

    println!("Provider verification completed successfully!");

    // Clean up: kill the provider process
    provider_process.kill()?;
    let _ = provider_process.wait();

    Ok(())
}
