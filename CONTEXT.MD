# rustGRPC - Project Context

## Purpose
This repository is a Rust gRPC project scaffold that will use the Tokio ecosystem.
The target stack is:
- `tonic-build = "0.4"` for `.proto` code generation during build time
- `tonic` for gRPC client/server runtime
- `prost` as the Protocol Buffers codegen/runtime used by tonic
- `hyper` for high-performance HTTP/2 transport (used by tonic)
- `tokio` as the async runtime

## Current Repository State
- Crate name: `rustGRPC`
- Rust edition: `2024`
- Main entrypoint: `src/main.rs`
- Modules declared: `src/client.rs`, `src/server.rs`
- Current status: minimal scaffold; gRPC dependencies and protobuf generation pipeline are not yet wired

## Intended Architecture
The project is expected to follow a classic tonic layout:
1. **Schema layer** (`proto/*.proto`)
   - Define gRPC services and messages.
2. **Build/codegen layer** (`build.rs` + `tonic-build`)
   - Compile `.proto` files at build time into Rust code (prost-based).
3. **Runtime layer** (`src/server.rs`, `src/client.rs`, `src/main.rs`)
   - Server implementation using tonic server traits.
   - Client implementation using generated tonic client.
   - Entrypoint to run server/client mode (or separate binaries later).

## Recommended File/Folder Layout
```text
rustGRPC/
  Cargo.toml
  build.rs                  # invokes tonic_build to compile proto files
  proto/
    hello.proto             # service and message contracts
  src/
    server.rs               # tonic server implementation
    client.rs               # tonic client calls
  CONTEXT.MD                # this file
```

## Dependency Direction
Expected `Cargo.toml` direction (versions to finalize during implementation):
- Runtime dependencies:
  - `tonic`
  - `prost`
  - `tokio` (with async/runtime macros as needed)
  - `hyper` (transitively used by tonic; explicit pin optional unless directly used)
- Build dependency:
  - `tonic-build` (compiles .proto fields via build.rs)

## Build and Execution Flow (Target)
1. `cargo build`
   - Runs `build.rs`.
   - `tonic-build` compiles `.proto` definitions into generated Rust modules.
2. `cargo run --bin server` or `cargo run --bin client`
   - Starts application entrypoints defined in `Cargo.toml`.

## Key Technical Notes
- `.proto` defines the `Greeter` service under `xpto.exemplo.v1` package with:
  - `SayHello` (unary)
  - `SayHelloNTimes` (server streaming)
  - `SayHelloToEveryOne` (client streaming)
  - `SayHelloToEachOne` (bidirectional streaming)
- `tonic` integrates with `prost` for generated message/service code.
- `tonic` runs on top of HTTP/2 transport powered by `hyper`.
- `tokio` provides async task scheduling, networking, and runtime services.
- Generated code is usually included via `tonic::include_proto!(...)` and should stay source-of-truth aligned with `proto/`.

## Immediate Next Steps
1. Add gRPC dependencies to `Cargo.toml` (`tonic`, `prost`, `tokio`) and build dependency `tonic-build`. Configure `[[bin]]` for server and client.
2. Add `proto/hello.proto` with the `Greeter` service definition.
3. Add `build.rs` to compile protobufs.
4. Implement server (`src/server.rs`) and client (`src/client.rs`).

## Quick Start Commands (Once Wired)
```powershell
cargo build
cargo run --bin hello-server
cargo run --bin hello-client
```

## Primary Files to Inspect First
- `Cargo.toml`
- `build.rs` (when added)
- `proto/*.proto` (when added)
- `src/main.rs`
- `src/server.rs`
- `src/client.rs`

