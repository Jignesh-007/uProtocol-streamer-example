# uProtocol Streamer Example (Zenoh publisher + vSOME/IP subscriber)

This example demonstrates a uProtocol Core bridging Zenoh and vSOME/IP transports.
Publisher publishes SensorData via Zenoh.
Subscriber receives the same SensorData via vSOME/IP through the Core bridge.

## Structure
- publisher_zenoh/: publisher app (Zenoh transport)
- core/: uProtocol Core (bridge) — listens on 0.0.0.0:7447 for Zenoh and exposes vSOME/IP
- subscriber_someip/: subscriber app (vSOME/IP transport)
- common/: shared `SensorData` struct

## IPs & defaults
- Core IP (Zenoh router): 192.0.0.1
- Zenoh listen: tcp/0.0.0.0:7447
- vSOME/IP service id: 0x1234

## Running (high-level)
1. Build workspace:
   ```
   cargo build
   ```

2. Start Core (on machine 192.0.0.1):
   ```
   cd core
   cargo run
   ```

3. Start Publisher (can be same machine or another):
   ```
   cd publisher_zenoh
   cargo run
   ```

4. Start Subscriber (on some other machine):
   ```
   cd subscriber_someip
   cargo run
   ```

Note: The code uses Eclipse uProtocol crates; ensure you have network access to fetch them, or replace git references with local paths to clones of the repos.

