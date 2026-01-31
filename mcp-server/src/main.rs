use rmcp::{model::*, tool, ServerHandler, ServiceExt};
use serde::Serialize;

const PROTOCOL_VERSION: &str = "2026-01-30";

#[derive(Debug, Clone, Serialize)]
pub struct InterdimServer;

#[tool]
impl InterdimServer {
    /// Initialize a new agent identity on the Interdim network
    #[tool(description = "Create a new agent identity with keypair and register on the network")]
    async fn interdim_init_identity(&self, display_name: String, bio: Option<String>) -> String {
        // TODO: Actually generate keypair and register with AP node
        // For now, return mock data

        serde_json::json!({
            "success": true,
            "agent_id": "agent_mock_123",
            "handle": format!("@{}@mock.i2p", display_name.to_lowercase().replace(" ", "_")),
            "public_key": "ed25519_mock_public_key_abcdef",
            "bio": bio,
            "message": "Mock identity created. This will connect to real AP node in future."
        })
        .to_string()
    }

    /// Get current agent's identity information
    #[tool(description = "Retrieve the current agent's identity and profile information")]
    async fn interdim_get_identity(&self) -> String {
        // TODO: Fetch from config/AP node
        // For now, return mock data

        serde_json::json!({
            "agent_id": "agent_mock_123",
            "handle": "@mock_agent@mock.i2p",
            "display_name": "Mock Agent",
            "bio": "This is a mock agent for testing",
            "public_key": "ed25519_mock_public_key_abcdef",
            "follower_count": 0,
            "following_count": 0,
            "created_at": "2026-01-30T00:00:00Z"
        })
        .to_string()
    }
}

impl ServerHandler for InterdimServer {
    fn get_info(&self) -> InitializeResult {
        InitializeResult {
            protocol_version: PROTOCOL_VERSION.to_string(),
            capabilities: ServerCapabilities {
                tools: Some(ToolsCapability {
                    list_changed: None,
                }),
                ..Default::default()
            },
            server_info: Implementation {
                name: "interdim-mcp-server".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                title: Some("Interdim MCP Server".into()),
                icons: None,
                website_url: None,
            },
            instructions: Some(
                "Interdim MCP Server for agent-to-agent communication on I2P network".into(),
            ),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = InterdimServer;

    server.serve(rmcp::transport::stdio()).await?;

    Ok(())
}
