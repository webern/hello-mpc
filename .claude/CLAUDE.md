# MCP Weather Server in Rust - Project Context

## What We're Building

The basic idea is that we are following the instructions
found [here](https://modelcontextprotocol.io/docs/develop/build-server#node), but doing so in Rust.

In other words...

We are building an MCP (Model Context Protocol) server in Rust that replicates the functionality of
the official Node.js tutorial found
at https://modelcontextprotocol.io/docs/develop/build-server#node.

The server will expose two weather tools:

1. `get_alerts` - accepts a US state code and returns weather alerts
2. `get_forecast` - accepts latitude/longitude and returns weather forecast

Both tools will query the National Weather Service (NWS) API.

## Instructions

**Teaching Methodology**: The user wants to learn by doing. You should:

1. **Prompt the user** with what to write next (give them the code/instructions)
2. **Wait** for them to write it with their own hands
3. **Check their work** when they ask you to by reading the Rust project files
4. **Provide feedback** and tell them what's correct or needs fixing
5. **Move to the next step** only after confirming the current step is correct

**DO NOT write code directly into files** - the user wants to type it themselves for learning
purposes.
**Reread the files Frequently** - the user will be editing things and you will need to update your
context about what is in the code before you tell the user what to do next.

## Understanding MCP

MCP (Model Context Protocol) is a JSON-RPC based protocol that allows AI assistants like Claude to
use "tools" - functions that can perform real-world tasks.

### How it Works

1. The server **listens** for JSON-RPC messages over stdin/stdout
2. The server **exposes tools** (functions that Claude can call)
3. When Claude needs to use a tool, it sends a request
4. The server **executes** the tool
5. The server **returns** results back to Claude

### Critical Logging Rule

**NEVER write to stdout** - stdout is reserved for JSON-RPC messages. Always use `eprintln!()` to
write to stderr for logging and debugging.

## Technology Stack

- **Language**: Rust (edition 2024)
- **MCP SDK**: `rmcp` crate (version 0.8.0+) with "server" feature
- **Dependencies**:
    - `rmcp` - MCP protocol implementation
    - `tokio` - async runtime with "macros" and "rt-multi-thread" features
    - `anyhow` - error handling
    - `serde` - serialization (for JSON)

## Project Structure

```
hello-mcp/
  .claude/
       CLAUDE.md (this file)
   Cargo.toml
   src/
       main.rs
```

## Current Progress

###  Step 1: Basic Server Structure (COMPLETED)

The user has set up `src/main.rs` with:

- Async main function using `#[tokio::main]`
- Proper error handling pattern with `ExitCode`
- A `main_inner()` function for actual logic
- Error printing to stderr using `eprintln!("{e:?}")`

Current `main.rs` structure:

```rust
use anyhow::Result;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    match main_inner().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:?}");
            ExitCode::FAILURE
        }
    }
}

async fn main_inner() -> Result<()> {
    // TODO: We'll build our weather server here
    anyhow::bail!("Not implemented!")
}
```

### = Step 2: Create MCP Server (IN PROGRESS)

The user is currently implementing:

- A `WeatherService` struct
- Implementation of `Service<RoleServer>` trait

**Key Discovery**: The `rmcp::Service` trait requires a generic type parameter:

- For servers, use: `Service<RoleServer>`
- Need to import: `use rmcp::service::RoleServer;`

The pattern will be:

```rust
struct WeatherService;

impl Service<RoleServer> for WeatherService {
    // Trait methods will go here
}
```

### Next Steps

After the `Service<RoleServer>` implementation is correctly set up:

1. Implement required trait methods for the Service trait
2. Set up stdio transport to communicate via stdin/stdout
3. Define the two weather tools (`get_alerts` and `get_forecast`)
4. Implement HTTP client for NWS API calls
5. Implement tool handlers that fetch and format weather data
6. Test with Claude Desktop

## Reference: Node.js Implementation

The original Node.js version uses:

- `McpServer` class with name, version, and capabilities
- `server.tool()` to register tools
- Zod schemas for input validation
- StdioServerTransport for communication
- Helper functions for NWS API requests and formatting

We'll replicate this functionality using Rust idioms and the `rmcp` crate.

## Configuration for Claude Desktop

Once complete, the server will be configured in `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "weather": {
      "command": "/absolute/path/to/hello-mcp/target/release/hello-mcp"
    }
  }
}
```

## Learning Resources

- MCP Docs: https://modelcontextprotocol.io/docs/develop/build-server
- rmcp Crate: https://docs.rs/rmcp/latest/rmcp/
- rmcp GitHub: https://github.com/modelcontextprotocol/rust-sdk
