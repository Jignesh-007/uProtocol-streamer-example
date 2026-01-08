use common::SensorData;
use std::{ env, path::PathBuf, sync::Arc };
use serde_json;
use async_trait::async_trait;

use up_transport_vsomeip::UPTransportVsomeip;
use up_rust::{UTransport, StaticUriProvider, LocalUriProvider, UListener};


struct SubscriberListener(tokio::runtime::Runtime);
#[async_trait]
impl UListener for SubscriberListener {
    async fn on_receive(&self, msg: up_rust::UMessage) {
        self.0.spawn(async move {
            if let Some(payload) = msg.payload {
                match serde_json::from_slice::<SensorData>(&payload) {
                    Ok(data) => {
                        println!("Sensor Data : Id = {}, Value = {}", data.id, data.value);
                    }
                    Err(e) => {
                        println!("Received invalid JSON payload: {}", e);
                    }   
                }
            } else {
                println!("Received message with empty payload");
            }
        });
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Subscriber (SOME/IP) starting...");

    // Load SOME/IP transport config
    let cfg = env::args().nth(1)
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from("config.json"));
    let uri_provider = StaticUriProvider::new("sender", 0x12_ab13, 1);
    let source_filter = uri_provider.get_resource_uri(0x8001);
    let subscriber = StaticUriProvider::new("receiver", 0x11_ab14, 1);
    let subscriber_uri = subscriber.get_resource_uri(0);

    println!("cfg path = {}", cfg.display());
    println!("Subscribing to URI: {:?}", source_filter.to_string());
    println!("Subscriber URI: {:?}", subscriber_uri.to_string());

    let msg_rx_rt = tokio::runtime::Builder::new_multi_thread()
        .thread_name("msg_rx")
        .worker_threads(1)
        .build()?;

    let transport = UPTransportVsomeip::new_with_config(
            subscriber_uri,
            &subscriber.get_authority().to_string(), 
            &cfg, 
            None)
        .unwrap();

    transport
    .register_listener(
        &source_filter, 
        None, 
        Arc::new(SubscriberListener(msg_rx_rt))
    )
    .await?;

    tokio::signal::ctrl_c().await.map_err(anyhow::Error::from)
}
