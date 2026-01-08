use std::{env, path::PathBuf, sync::Arc, thread};
use anyhow::Result;
use tokio::time::{sleep, Duration};

use up_rust::{LocalUriProvider, StaticUriProvider, UTransport};
use up_transport_zenoh::UPTransportZenoh;
use up_transport_vsomeip::UPTransportVsomeip;
use up_streamer::{Endpoint, UStreamer};
use usubscription_static_file::USubscriptionStaticFile;

#[tokio::main]
async fn main() -> Result<()> {
    println!("uProtocol Core starting (bridge for Zenoh <-> SOME/IP)...");

    // Load core config (core_config.json)
    let zenoh_cfg = env::args().nth(1)
        .unwrap_or_else(|| "Zenoh.json".to_string());

    let someip_cfg = env::args().nth(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("SomeIP.json"));

    let route_cfg = env::args().nth(3)
        .unwrap_or_else(|| "Route.json".to_string());

    
    let zuri_provider = StaticUriProvider::new("sender", 0x12_ab13, 1);
    let zuri_authority = zuri_provider.get_authority().to_string();

    let uri_provider: StaticUriProvider = StaticUriProvider::new("receiver", 0x11_ab14, 1);
    let uri = uri_provider.get_resource_uri(0);
    let uri_authority = uri_provider.get_authority().to_string();

    // Initialize Zenoh transport
    let zenoh = UPTransportZenoh::builder(zuri_authority.clone())
        .expect("invalid authority name")
        .with_config_path(zenoh_cfg)
        .build()
        .await?;
    let zenoh_transport: Arc<dyn UTransport> = Arc::new(zenoh);
    let zenoh_endpoint = Endpoint::new(
        "zenoh_endpoint",
        &zuri_authority.clone(),
        zenoh_transport.clone()
    );
    println!("Zenoh transport initialized.");

    let authority = "Authority_Name".to_string();
    // Initialize vSOME/IP transport
    let someip = UPTransportVsomeip::new_with_config(
            uri.clone(),
            &authority,
            &someip_cfg,
            None)
        .unwrap();
    let someip_transport: Arc<dyn UTransport> = Arc::new(someip);
    let someip_endpoint = Endpoint::new(
        "someip_endpoint",
        &uri_authority.clone(),
        someip_transport.clone()
    );
    println!("vSOME/IP transport initialized.");

    let usub = Arc::new(USubscriptionStaticFile::new(route_cfg));
    let mut streamer = UStreamer::new(
        "up-streamer",
        16,
        usub
    )
    .expect("Failed to create UStreamer");

    streamer
        .add_forwarding_rule(zenoh_endpoint.clone(), someip_endpoint.clone())
        .await
        .expect("Failed to add forwarding rule from Zenoh to SOME/IP");

    /*streamer
        .add_forwarding_rule(someip_endpoint.clone(), zenoh_endpoint.clone())
        .await
        .expect("Failed to add forwarding rule from SOME/IP to Zenoh");*/

    println!("uProtocol Core running. Bridge is active.");

    thread::park();

    // Keep running
    loop {
        sleep(Duration::from_secs(60)).await;
    }
}
