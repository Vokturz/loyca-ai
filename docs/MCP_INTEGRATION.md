# MCP Integration

## Overview

Loyca.ai integrates with the **Model Context Protocol (MCP)** in two ways:

1. **MCP Client**: Connects to external MCP servers to extend the assistant's capabilities
2. **MCP Server**: Exposes Loyca.ai's user context and screen data to external tools

**MCP Specification**: https://modelcontextprotocol.io/

## MCP Client

**File**: `src-tauri/src/llm/mcp_client.rs`

The MCP client allows Loyca.ai to use tools provided by external MCP servers during chat conversations.

### Configuration

MCP servers are configured in the application settings and stored in the `config` table.

**Example Configuration**:
```json
{
  "mcp_servers": [
    {
      "name": "filesystem",
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "/home/user"]
    },
    {
      "name": "brave-search",
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-brave-search"],
      "env": {
        "BRAVE_API_KEY": "your-api-key"
      }
    }
  ]
}
```

### Tools Available via MCP Client

The assistant can use any tools exposed by connected MCP servers during conversations.

## MCP Server

**File**: `src-tauri/src/llm/mcp_server.rs`

The MCP server exposes Loyca.ai's internal data to external MCP clients.

### Exposed Tools

#### 1. `get-user-context`

Extracts the user's context from their recent activity.

**Parameters**: 
- `hours_ago` (optional): The number of hours ago to search for content (default: 1 hour).

**Returns**:
```json
{
  "focused_app": {
    "name": "Visual Studio Code",
    "window_title": "main.rs - loyca-ai",
    "focus_time_seconds": 1234
  },
  "recent_apps": [
    {"name": "Chrome", "focus_time_seconds": 567}
  ],
  "user_intention": "Coding and debugging",
  "user_state": "focused",
  "keywords": ["rust", "debugging", "coding"]
}
```

#### 2. `semantic-search-screenshots`

Performs semantic search on screenshot descriptions.

**Parameters**:
- `query`: Search query string
- `hours_ago` (optional): The number of hours ago to search for content.

**Returns**:
```json
{
  "results": [
    {
      "id": "screenshot-uuid",
      "description": "User coding in Rust IDE",
      "category": "code editor",
      "keywords": ["rust", "IDE"],
      "timestamp": 1705512345,
      "similarity": 0.92
    }
  ]
}
```

#### 3. `ocr-screenshot`

Performs OCR on a screenshot using its internal ID.

**Parameters**:
- `screenshot_id`: Screenshot Internal ID (u32)

**Returns**:
```json
{
  "text": "Extracted text from image",
  "confidence": 0.95
}
```

### Starting the MCP Server

The MCP server runs on HTTP and can be started via application settings or Tauri command.

**Default Port**: 8080 (configurable)

## Usage Examples

### Connecting to Loyca's MCP Server

**From Claude Desktop** (`claude_desktop_config.json`):
```json
{
  "mcpServers": {
    "loyca-context": {
      "command": "stdio-http-proxy",
      "url": "http://localhost:8080/mcp"
    }
  }
}
```

**Example Query**:
```
User: What have I been working on recently?
Claude: *calls get-user-context tool*
Claude: Based on your context, you've been focused on coding in Rust...
```

## Implementation Details

### Transport Types

- **Client**: Child process transport (spawns MCP server as subprocess)
- **Server**: HTTP transport (listens on localhost)

### Dependencies

- `rmcp` crate for MCP protocol implementation
- `axum` for HTTP server
- `tokio` for async runtime

## Related Code

- `src-tauri/src/llm/mcp_client.rs` - MCP client implementation
- `src-tauri/src/llm/mcp_server.rs` - MCP server implementation
- `src-tauri/src/llm/client.rs` - Integration with chat system

---

**Last Updated**: 2026-01-17
