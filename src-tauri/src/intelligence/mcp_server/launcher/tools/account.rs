use rmcp::handler::server::tool::ToolRoute;

use crate::account::commands::*;
use crate::account::models::Player;
use crate::intelligence::mcp_server::launcher::McpContext;
use crate::intelligence::mcp_server::model::MCPError;
use crate::mcp_tool;

fn strip_sensitive_player_info(players: &mut [Player]) {
  for player in players {
    player.avatar = Vec::new();
    player.textures = Vec::new();
  }
}

pub fn tool_routes() -> Vec<ToolRoute<McpContext>> {
  vec![
    mcp_tool!(
      "retrieve_player_list",
      "Retrieve all Minecraft account(player) profiles stored in the launcher, Microsoft profiles only.",
      |app, _params: rmcp::model::JsonObject| async move {
        let mut players = retrieve_player_list(app)?;
        // remove token and base64 texture data in MCP responses to reduce context length.
        strip_sensitive_player_info(&mut players);
        Ok(players)
      }
    ),
    mcp_tool!(
      "select_player",
      "A shortcut tool to update selected player by its ID in launcher config, which will be used for Minecraft game launches. Player ID can be obtained from retrieve_player_list tool.",
      |app, params|
      #[serde(deny_unknown_fields)]
      {
        #[schemars(description = "Player profile ID returned by `retrieve_player_list`.")]
        id: String,
      } => async move {
        let id = params.id.trim();
        let value =
          serde_json::to_string(&id).map_err(|e| sjmcl_types::error::BGUMCLError(e.to_string()))?;
        crate::launcher_config::commands::update_launcher_config(
          app,
          "states.shared.selectedPlayerId".to_string(),
          value,
        )
      }
    ),
    mcp_tool!(
      "delete_player",
      "Delete a Minecraft player account from the launcher by player ID. Requires confirm=true. Player ID can be obtained from retrieve_player_list tool.",
      |app, params|
      #[serde(deny_unknown_fields)]
      {
        #[schemars(description = "Player profile ID returned by `retrieve_player_list`.")]
        player_id: String,
        #[schemars(description = "Must be true to confirm deleting this player account.")]
        confirm: bool,
      } => async move {
        if !params.confirm {
          return Err(MCPError::ToolNeedsConfirmation.into());
        }

        delete_player(app, params.player_id).await
      }
    ),
    mcp_tool!(
      "refresh_player",
      refresh_player,
      "Refresh authentication for a Microsoft player account. Player ID can be obtained from retrieve_player_list tool.",
      #[serde(deny_unknown_fields)]
      {
        #[schemars(description = "Microsoft player profile ID returned by `retrieve_player_list`.")]
        player_id: String,
      }
    ),
  ]
}
