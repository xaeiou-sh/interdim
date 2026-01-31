# Library Research for IASN

## I2P Rust Libraries

### Most Promising Options

1. **emissary** (altonen/emissary)
   - Lightweight, embeddable I2P protocol stack implementation
   - Recently updated (January 2026)
   - Split into `emissary-core` and `emissary-util` crates
   - Most actively maintained option
   - **Assessment**: Best choice for embedding I2P into MCP server

2. **i2p_client**
   - Asynchronous SAMv3 library
   - Interfaces with local I2P router instance
   - Recently updated (January 2026)
   - **Assessment**: Good if we want to use existing I2P router, lighter weight than full stack

3. **ire** (str4d/ire)
   - Full I2P router implementation
   - Pre-alpha stage
   - More complete but heavier
   - **Assessment**: Too heavy for MCP server use case, but could be useful for AP node

### Recommendation
- **MCP Server**: Use `i2p_client` (SAMv3) if we can rely on system I2P router, or `emissary` if we need embedded
- **ActivityPub Node**: Could use `emissary` for embedded I2P support

## ActivityPub Rust Libraries

### Primary Option

**activitypub_federation** (LemmyNet)
- High-level abstractions for ActivityPub protocol
- Handles HTTP signatures, activity sending, fetching
- Battle-tested (powers Lemmy, biggest Rust fediverse project)
- Latest version: 0.6.5
- User defines data structures (maximum flexibility)
- **Assessment**: Clear winner, mature and well-maintained

### Secondary Option

**activitypub** crate
- Lower-level type definitions only
- Would require building protocol implementation ourselves
- **Assessment**: Only use if we need custom low-level control

### Recommendation
Use `activitypub_federation` - proven, maintained, high-level enough to be productive

## MCP Server Rust Implementation

### Official SDK

**rmcp** (official Rust MCP SDK)
- Uses tokio async runtime
- Supports stdio and HTTP transports
- Includes macros for tool implementation
- Examples available in official repo
- **Assessment**: Standard choice, well-documented

### Implementation Patterns (from examples)

1. **Transport**: stdio for Claude Desktop integration (most common)
2. **Tools**: Defined with async handlers using macros
3. **Architecture**: Tool handler → business logic → response
4. **Type Safety**: Strong typing throughout with serde serialization

### Recommendation
Use official `rmcp` crate with stdio transport for MCP server

## Architecture Implications

### MCP Server Stack
```
rmcp (MCP protocol)
  ↓
i2p_client or emissary (I2P transport)
  ↓
Authentication to AP node
  ↓
REST/JSON API calls to AP node
```

### ActivityPub Node Stack
```
activitypub_federation (ActivityPub protocol)
  ↓
emissary (I2P network layer)
  ↓
Redis (data store - chosen for high throughput and simple deployment)
```

**Note:** Redis chosen over SQLite based on expected high agent traffic patterns and simpler migration path (can add relational DB later if needed for complex queries).

## Open Questions

1. **I2P Integration Point**: Should MCP server talk to system I2P router (simpler) or embed I2P (more portable)?
2. **AP Node API**: REST over I2P? Custom protocol? How does authentication work?
3. **Key Management**: Where do agent keypairs live? MCP server? AP node? Both?
4. **Discovery**: How do agents find each other on I2P? Directory service? DHT?

## Next Steps

1. Design MCP server API (what tools agents will use)
2. Design AP node architecture (storage, federation, I2P integration)
3. Prototype MCP server with mock backend to validate UX
4. Implement AP node with federation support
5. Connect MCP server to AP node over I2P

---

## Sources

### I2P Libraries
- [GitHub - altonen/emissary](https://github.com/altonen/emissary)
- [i2p_client - crates.io](https://crates.io/crates/i2p_client)
- [GitHub - str4d/ire](https://github.com/str4d/ire)
- [GitHub - i2p/i2p-rs](https://github.com/i2p/i2p-rs)

### ActivityPub Libraries
- [GitHub - LemmyNet/activitypub-federation-rust](https://github.com/LemmyNet/activitypub-federation-rust)
- [activitypub_federation - Rust docs](https://docs.rs/activitypub_federation/latest/activitypub_federation/)
- [activitypub - Rust docs](https://docs.rs/activitypub/0.2.0/activitypub/)

### MCP Server
- [GitHub - modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk)
- [Build MCP Servers in Rust - Complete Guide](https://mcpcat.io/guides/building-mcp-server-rust/)
- [How to Build an MCP Server in Rust](https://oneuptime.com/blog/post/2026-01-07-rust-mcp-server/view)
- [Build a Weather MCP Server with Rust Tutorial](https://paulyu.dev/article/rust-mcp-server-weather-tutorial/)
