use tonic::transport::Channel;
use tonic::Request;

// Include the generated protobuf code
pub mod bundle {
    tonic::include_proto!("block_engine");
}

use bundle::bundle_service_client::BundleServiceClient;
use bundle::SubscribeBundlesRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing Jito gRPC connection...");
    
    // Test different endpoints
    let endpoints = vec![
        "https://mainnet.block-engine.jito.wtf:443",
        "https://relay.mainnet.block-engine.jito.wtf:443",
        "https://mainnet.block-engine.jito.wtf",
        "https://relay.mainnet.block-engine.jito.wtf",
    ];
    
    for endpoint in endpoints {
        println!("Trying endpoint: {}", endpoint);
        
        match Channel::from_shared(endpoint.to_string()) {
            Ok(channel) => {
                match channel.connect().await {
                    Ok(connected_channel) => {
                        println!("✅ Successfully connected to {}", endpoint);
                        
                        // Try to create a client
                        let client = BundleServiceClient::new(connected_channel);
                        println!("✅ Successfully created gRPC client");
                        
                        // Try to subscribe (this will likely fail but we'll see the error)
                        let request = Request::new(SubscribeBundlesRequest {});
                        match client.subscribe_bundles(request).await {
                            Ok(_) => {
                                println!("✅ Successfully subscribed to bundles!");
                                return Ok(());
                            }
                            Err(e) => {
                                println!("❌ Subscription failed: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        println!("❌ Connection failed: {}", e);
                    }
                }
            }
            Err(e) => {
                println!("❌ Invalid endpoint: {}", e);
            }
        }
        
        println!("---");
    }
    
    println!("All endpoints failed");
    Ok(())
} 