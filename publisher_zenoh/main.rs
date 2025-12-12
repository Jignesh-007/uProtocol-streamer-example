use common::SensorData;
use up_rust::UPayloadFormat;
use std::time::Duration;
use tokio::time::sleep;

use up_rust::{UMessageBuilder, UTransport, StaticUriProvider, LocalUriProvider};
use up_transport_zenoh::UPTransportZenoh;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Publisher (Zenoh) starting...");

    let config_str = std::env::args().nth(1).unwrap_or_else(|| "config.json".to_string());
    let uri_provider = StaticUriProvider::new("sender", 0x12_ab13, 1);
    let transport = UPTransportZenoh::builder(uri_provider.get_authority())
        .expect("invalid authority name")
        .with_config_path(config_str)
        .build()
        .await?;

    let topic = uri_provider.get_resource_uri(0x8001);
    println!("Publishing to topic: {}", topic.to_string());
    let mut count: u32 = 0;
    loop {
        count += 1;
        let msg = SensorData { id: count, value: 20.0 + (count as f64)*0.5 };
        let payload = serde_json::to_vec(&msg)?;
        println!("Publishing: {:?}", msg);
        let umsg = UMessageBuilder::publish(topic.clone()).
            build_with_payload(payload, UPayloadFormat::UPAYLOAD_FORMAT_JSON)?;
        transport.send(umsg).await?;
        sleep(Duration::from_secs(1)).await;
    }
}
