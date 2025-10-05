# Retrofit Project Structure

This document describes the directory structure of the Retrofit workspace.

## Overview

Retrofit is organized as a Cargo workspace with multiple crates:

```
ferrite/                       # Workspace root
├── ferrite-core/              # Main library crate
│   ├── src/                   # Library source code
│   │   ├── lib.rs            # Library entry point
│   │   ├── client.rs         # HTTP client implementation
│   │   ├── request.rs        # Request builder
│   │   ├── error.rs          # Error types
│   │   ├── interceptor.rs    # Interceptor trait and chain
│   │   └── interceptors/     # Built-in interceptors
│   │       ├── mod.rs
│   │       ├── logging.rs    # Logging interceptor
│   │       ├── auth.rs       # Authentication interceptor
│   │       └── retry.rs      # Retry interceptor
│   ├── examples/             # Usage examples
│   └── Cargo.toml            # Library dependencies
│
├── ferrite-macros/           # Procedural macros crate
│   ├── src/
│   │   ├── lib.rs           # Macro implementations
│   │   ├── method.rs        # HTTP method parsing
│   │   └── params.rs        # Parameter parsing
│   └── Cargo.toml           # Macro dependencies
│
├── Cargo.toml               # Workspace configuration
├── README.md                # Project documentation
├── QUICKSTART.md            # Quick start guide
├── ROADMAP.md               # Development roadmap
└── CHANGELOG.md             # Version history
```

## Crates

### ferrite-core

The main library crate containing all core functionality:

- **HTTP Client**: Type-safe HTTP client built on reqwest
- **Request Builder**: Fluent API for building requests
- **Error Handling**: Comprehensive error types
- **Interceptors**: Middleware system for request/response processing
- **Async Support**: Full async/await support with tokio

**Package name**: `ferrite`
**Location**: `ferrite-core/`

### ferrite-macros

Procedural macros for declarative API definitions:

- **#[api]**: Define API traits
- **HTTP Methods**: `#[get]`, `#[post]`, `#[put]`, `#[delete]`, `#[patch]`
- **Code Generation**: Automatic implementation generation

**Package name**: `ferrite-macros`
**Location**: `ferrite-macros/`

## Workspace Configuration

The workspace is configured in the root `Cargo.toml`:

```toml
[workspace]
members = [
    "ferrite-core",
    "ferrite-macros",
]
resolver = "2"
```

## Building

### Build entire workspace
```bash
cargo build
```

### Build specific crate
```bash
cargo build -p ferrite
cargo build -p ferrite-macros
```

### Run tests
```bash
cargo test --workspace
```

### Run examples
```bash
cargo run -p ferrite --example simple_usage
```

### Generate documentation
```bash
cargo doc --workspace --no-deps --open
```

## Dependencies

### Shared Dependencies

Defined in `[workspace.dependencies]` for consistency:

- **reqwest**: HTTP client
- **tokio**: Async runtime
- **serde/serde_json**: Serialization
- **thiserror**: Error handling
- **async-trait**: Async traits
- **syn/quote/proc-macro2**: Macro development

### Crate-specific Dependencies

Each crate can use workspace dependencies or define its own:

```toml
# In ferrite-core/Cargo.toml
[dependencies]
reqwest = { version = "0.11", features = ["json"] }
ferrite-macros = { path = "../ferrite-macros", version = "0.3.0" }
```

## Development Workflow

### Adding a new feature

1. Implement in appropriate crate (`ferrite-core` or `ferrite-macros`)
2. Add tests in the same crate
3. Update examples if needed
4. Update documentation

### Publishing

The crates should be published in order:

1. `ferrite-macros` (no dependencies on other workspace crates)
2. `ferrite` (depends on `ferrite-macros`)

```bash
cd ferrite-macros && cargo publish
cd ../ferrite-core && cargo publish
```

## Benefits of Workspace Structure

1. **Separation of Concerns**: Macros and core library are independent
2. **Incremental Compilation**: Only changed crates rebuild
3. **Shared Dependencies**: Single version across workspace
4. **Easy Testing**: Test all crates together or individually
5. **Clear Organization**: Each crate has a focused purpose

## Migration Notes

Previous structure (single crate):
```
ferrite/
├── src/
├── examples/
└── Cargo.toml
```

New structure (workspace):
```
ferrite/
├── ferrite-core/        # Library moved here
├── ferrite-macros/      # Macros separated
└── Cargo.toml           # Workspace config
```

### For Library Users

No changes needed! Import remains the same:
```rust
use ferrite::{Retrofit, Result};
use ferrite::{api, get, post};
```

The published crate name is still `ferrite` (from `ferrite-core/`).

## Version Management

All crates share the same version number (currently `0.3.0`):

- `ferrite`: 0.3.0
- `ferrite-macros`: 0.3.0

This ensures compatibility and simplifies dependency management.

## Future Structure

Potential additions:

```
ferrite/
├── ferrite-core/          # Core library
├── ferrite-macros/        # Macros
├── ferrite-cli/           # CLI tool (future)
├── ferrite-mock/          # Mock server (future)
└── ferrite-codegen/       # OpenAPI codegen (future)
```

---

**Last Updated**: 2025-10-04
**Version**: 0.3.0
