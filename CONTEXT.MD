# rustGRPC - Project Context

## Purpose
This repository is a Rust gRPC example using the Tokio ecosystem.
It demonstrates unary, server-streaming, client-streaming, and bidirectional-streaming RPCs with `tonic` + `prost`.

## Current Repository State
- Crate name: `rustGRPC`
- Rust edition: `2024`
- Entrypoints are configured as binaries in `Cargo.toml`:
  - `hello-server` -> `src/server.rs`
  - `hello-client` -> `src/client.rs`
- Protobuf schema exists at `proto/hello.proto`.
- Build-time protobuf code generation is active via `build.rs`.
- `cargo check` succeeds (last check: 2026-04-23)

## Runtime/Build Stack in Use
- Runtime dependencies:
  - `tonic = "0.4"`
  - `prost = "0.7"`
  - `tokio = "1"` (features: `macros`, `rt-multi-thread`, `sync`)
  - `futures = "0.3"`
  - `tokio-stream = "0.1"` (feature: `net`)
  - `async-stream = "0.3"`
- Build dependency:
  - `tonic-build = "0.4.2"`

## File/Folder Layout (current)
```text
rustGRPC/
  Cargo.toml
  build.rs
  proto/
    hello.proto
  src/
    server.rs
    client.rs
  CONTEXT.MD
```

## Protobuf Contract (current)
`proto/hello.proto` uses package `proto` and defines:
- Messages:
  - `HelloRequest { name, times }`
  - `HelloResponse { msg }`
- Service: `Greeter`
  - `SayHello` (unary)
  - `SayHelloNTimes` (server streaming)
  - `SayHelloToEveryOne` (client streaming)
  - `SayHelloToEachOne` (bidirectional streaming)

## Build/Codegen Notes
- Generated Rust code is consumed through:
  - `tonic::include_proto!("proto")`
- `build.rs` currently contains two functions:
  - `main()` (active): uses `tonic_build::compile_protos("proto/hello.proto")`
  - `main2()` (unused): older configurable form (`tonic_build::configure()`)

## Runtime Notes
- Server (`src/server.rs`):
  - Binds to `[::1]:6000`
  - Implements all 4 `Greeter` RPC methods in `MyGreeter`
- Client (`src/client.rs`):
  - Calls all 4 RPC methods sequentially
  - Connect string is currently `https://[::1]:6000`

## Important Observation
- The server setup shown in `src/server.rs` does not configure TLS, but the client currently uses an `https://` endpoint.
- Depending on tonic/hyper behavior in this setup, connection attempts may fail at runtime due to transport/TLS mismatch.

## Commands
```powershell
cargo check
cargo run --bin hello-server
cargo run --bin hello-client
```

## Primary Files to Inspect
- `Cargo.toml`
- `build.rs`
- `proto/hello.proto`
- `src/server.rs`
- `src/client.rs`
