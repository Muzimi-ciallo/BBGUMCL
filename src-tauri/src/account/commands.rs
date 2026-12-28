use crate::account::helpers::{microsoft, misc};
use crate::account::models::{
  AccountError, AccountInfo, DeviceAuthResponseInfo, Player, PlayerType,
};

use crate::account::helpers::microsoft::models::{MicrosoftFriendAction, MicrosoftFriendList};
use crate::launcher_config::models::LauncherConfig;
use sjmcl_types::error::BGUMCLResult;
use sjmcl_types::storage::Storage;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[tauri::command]
pub fn retrieve_player_list(app: AppHandle) -> BGUMCLResult<Vec<Player>> {
  let account_binding = app.state::<Mutex<AccountInfo>>();
  let account_state = account_binding.lock()?;

  let player_list: Vec<Player> = account_state
    .clone()
    .players
    .into_iter()
    .filter(|p| p.player_type == PlayerType::Microsoft)
    .map(Player::from)
    .collect();

  // ensure a player is selected when player_list is not empty
  if !player_list.is_empty() {
    let config_binding = app.state::<Mutex<LauncherConfig>>();
    let mut config_state = config_binding.lock()?;
    if !player_list
      .iter()
      .any(|player| player.id == config_state.states.shared.selected_player_id)
    {
      config_state.partial_update(
        &app,
        "states.shared.selected_player_id",
        &serde_json::to_string(&player_list[0].id).unwrap_or_default(),
      )?;
      config_state.save()?;
    }
  }

  Ok(player_list)
}

#[tauri::command]
pub fn microsoft_configured() -> bool {
  microsoft::oauth::configured()
}

#[tauri::command]
pub async fn fetch_oauth_code(
  app: AppHandle,
  server_type: PlayerType,
) -> BGUMCLResult<DeviceAuthResponseInfo> {
  if server_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }
  let state = app.state::<Mutex<AccountInfo>>();
  let attempt = {
    let mut accounts = state.lock()?;
    accounts.cancel_authorization();
    accounts.oauth_attempt
  };
  let info = microsoft::oauth::device_authorization(&app).await?;
  let mut accounts = state.lock()?;
  if accounts.oauth_attempt != attempt {
    return Err(AccountError::Cancelled.into());
  }
  accounts.pending_authorization = Some(info.clone());
  Ok(info)
}

#[tauri::command]
pub async fn add_player_oauth(
  app: AppHandle,
  server_type: PlayerType,
  auth_info: DeviceAuthResponseInfo,
) -> BGUMCLResult<()> {
  if server_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }
  let player = microsoft::oauth::login(&app, auth_info).await?;
  misc::add_player(&app, player)
}

#[tauri::command]
pub async fn relogin_player_oauth(
  app: AppHandle,
  player_id: String,
  auth_info: DeviceAuthResponseInfo,
) -> BGUMCLResult<()> {
  let old = misc::get_player_by_id(&app, &player_id)?.ok_or(AccountError::NotFound)?;
  if old.player_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }
  let mut new = microsoft::oauth::login(&app, auth_info).await?;
  if new.uuid != old.uuid {
    return Err(AccountError::Invalid.into());
  }
  new.id = player_id.clone();
  misc::update_player_by_id(&app, &player_id, new)
}
#[tauri::command]
pub fn cancel_oauth(app: AppHandle) -> BGUMCLResult<()> {
  let account_binding = app.state::<Mutex<AccountInfo>>();
  let mut account_state = account_binding.lock()?;
  account_state.cancel_authorization();

  Ok(())
}

#[tauri::command]
pub async fn delete_player(app: AppHandle, player_id: String) -> BGUMCLResult<()> {
  {
    let account_binding = app.state::<Mutex<AccountInfo>>();
    let mut account_state = account_binding.lock()?;

    let config_binding = app.state::<Mutex<LauncherConfig>>();
    let mut config_state = config_binding.lock()?;

    let initial_len = account_state.players.len();
    account_state.players.retain(|s| s.id != player_id);
    if account_state.players.len() == initial_len {
      return Err(AccountError::NotFound.into());
    }

    if config_state.states.shared.selected_player_id == player_id {
      config_state.partial_update(
        &app,
        "states.shared.selected_player_id",
        &serde_json::to_string(
          &account_state
            .players
            .first()
            .map_or("".to_string(), |player| player.id.clone()),
        )
        .unwrap_or_default(),
      )?;
      config_state.save()?;
    }

    account_state.save()?;
  }

  Ok(())
}
#[tauri::command]
pub async fn refresh_player(app: AppHandle, player_id: String) -> BGUMCLResult<()> {
  let player = misc::get_player_by_id(&app, &player_id)?.ok_or(AccountError::NotFound)?;

  let refreshed_player = microsoft::oauth::refresh(&app, &player).await?;
  misc::update_player_by_id(&app, &player_id, refreshed_player)
}
#[tauri::command]
pub async fn retrieve_microsoft_friend_list(
  app: AppHandle,
  cur_player_id: String,
) -> BGUMCLResult<MicrosoftFriendList> {
  let player = misc::get_player_by_id(&app, &cur_player_id)?.ok_or(AccountError::NotFound)?;

  if player.player_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }

  microsoft::friends::retrieve_friend_list(&app, &player).await
}

#[tauri::command]
pub async fn update_microsoft_friend(
  app: AppHandle,
  cur_player_id: String,
  tgt_player_name: Option<String>,
  tgt_player_uuid: Option<String>,
  action: MicrosoftFriendAction,
) -> BGUMCLResult<MicrosoftFriendList> {
  let player = misc::get_player_by_id(&app, &cur_player_id)?.ok_or(AccountError::NotFound)?;

  if player.player_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }

  let tgt_player_name = tgt_player_name
    .map(|name| name.trim().to_string())
    .filter(|name| !name.is_empty());
  let tgt_player_uuid = match tgt_player_uuid {
    Some(uuid) if !uuid.is_empty() => {
      Some(uuid::Uuid::parse_str(&uuid).map_err(|_| AccountError::Invalid)?)
    }
    _ => None,
  };

  microsoft::friends::update_friend(&app, &player, tgt_player_name, tgt_player_uuid, action).await
}
