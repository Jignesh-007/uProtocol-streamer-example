# uProtocol Streamer Example (Zenoh publisher + vSOME/IP subscriber)

This workspace demonstrates a uProtocol bridge between Zenoh and vSOME/IP.

- `publisher` publishes `SensorData` over Zenoh.
- `router` forwards messages between Zenoh and vSOME/IP.
- `subscriber` receives the forwarded `SensorData` over vSOME/IP.

## Workspace Layout
- `publisher_zenoh/`: publisher binary (`publisher`)
- `router/`: bridge binary (`router`)
- `subscriber_someip/`: subscriber binary (`subscriber`)
- `common/`: shared message model (`SensorData`)

## Default Configs
- Router Zenoh config: `router/Zenoh.json` (listens on `tcp/0.0.0.0:7447`)
- Router SOME/IP config: `router/SomeIP.json`
- Router route map: `router/Route.json`
- Publisher Zenoh config: `publisher_zenoh/config.json` (peer endpoint `tcp/0.0.0.0:7448`)
- Subscriber SOME/IP config: `subscriber_someip/config.json`

## Prerequisites
- Rust toolchain (`cargo`)
- C/C++ build tooling needed by `up-transport-vsomeip` (for example `cmake`, `clang`, `g++`)
- Network access to fetch git dependencies

`up-transport-vsomeip` requires explicit C++ include paths at build time:

```bash
CPP_VER="$(g++ -dumpfullversion -dumpversion | cut -d. -f1)"
export GENERIC_CPP_STDLIB_PATH="/usr/include/c++/${CPP_VER}"
export ARCH_SPECIFIC_CPP_STDLIB_PATH="/usr/include/x86_64-linux-gnu/c++/${CPP_VER}"
```

If your distro/arch uses different include folders, adjust those two paths.

## Build

```bash
cargo build
```

## Run

Start each component in a separate terminal from workspace root, and keep them running.

With the current configs in this repo (`routing: "uP_Someip"`), the subscriber is the SOME/IP routing host.
Use this startup order:

1. Start subscriber (terminal 1):

```bash
VSOMEIP_CONFIGURATION=subscriber_someip/config.json cargo run -p subscriber -- subscriber_someip/config.json
```

2. Start router/bridge (terminal 2):

```bash
VSOMEIP_CONFIGURATION=router/SomeIP.json cargo run -p router -- router/Zenoh.json router/SomeIP.json router/Route.json
```

3. Start publisher (terminal 3):

```bash
cargo run -p publisher -- publisher_zenoh/config.json
```

Expected subscriber output includes `Sensor Data : Id = ..., Value = ...`.

## Notes
- Dependency revisions are pinned in workspace `Cargo.toml`; keep `up-rust`, transports, and streamer revisions aligned when updating.
- The workspace uses `[patch.crates-io]` for `up-rust` to avoid mixed-source type mismatches.
- In this environment, set `VSOMEIP_CONFIGURATION` when launching router/subscriber so vsomeip reliably uses the intended JSON file.

## Troubleshooting

1. `cargo build` fails in `vsomeip-sys` with:
	`You must supply the path to generic C++ stdlib`

	Export the include paths, then build again:

	```bash
	CPP_VER="$(g++ -dumpfullversion -dumpversion | cut -d. -f1)"
	export GENERIC_CPP_STDLIB_PATH="/usr/include/c++/${CPP_VER}"
	export ARCH_SPECIFIC_CPP_STDLIB_PATH="/usr/include/x86_64-linux-gnu/c++/${CPP_VER}"
	cargo build
	```

	For ARM64, the second path is commonly:

	```bash
	export ARCH_SPECIFIC_CPP_STDLIB_PATH="/usr/include/aarch64-linux-gnu/c++/${CPP_VER}"
	```

2. Git dependency fetch/update fails

	Check network/proxy access to GitHub first, then force refresh:

	```bash
	cargo clean
	cargo update
	cargo build -vv
	```

3. Router starts, but subscriber does not print `SensorData`

	Use this startup order: `subscriber` -> `router` -> `publisher`.
	Confirm the route mapping in `router/Route.json` still maps sender to receiver.
	Make sure router and subscriber are started with `VSOMEIP_CONFIGURATION=...` as shown in the Run section.

4. Subscriber/router always bind to `lo` (127.0.0.1) instead of `eth0`

	This means vsomeip is using fallback/default config.
	Start with explicit config env vars:

	```bash
	VSOMEIP_CONFIGURATION=subscriber_someip/config.json cargo run -p subscriber -- subscriber_someip/config.json
	VSOMEIP_CONFIGURATION=router/SomeIP.json cargo run -p router -- router/Zenoh.json router/SomeIP.json router/Route.json
	```

