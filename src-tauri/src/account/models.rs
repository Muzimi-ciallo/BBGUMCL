use serde::{Deserialize, Serialize};
use sjmcl_types::storage::Storage;
use std::path::PathBuf;
use strum_macros::{Display, EnumIter, EnumString};
use uuid::Uuid;

use crate::APP_DATA_DIR;
use crate::account::constants::ACCOUNTS_FILE_NAME;

use crate::account::helpers::skin::draw_avatar;
use crate::utils::image::ImageWrapper;

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub enum PlayerType {
  #[serde(rename = "microsoft")]
  Microsoft,
}
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize, Display, Default, EnumIter)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum PresetRole {
  #[default]
  Steve,
  Alex,
}

#[derive(
  Debug, PartialEq, Eq, Clone, Serialize, Deserialize, Display, Default, EnumIter, EnumString,
)]
#[serde(rename_all = "UPPERCASE")]
#[strum(serialize_all = "UPPERCASE")]
pub enum TextureType {
  #[default]
  Skin,
  Cape,
}

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Display, Default, EnumIter, EnumString)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum SkinModel {
  #[default]
  Default,
  Slim,
}

impl<'de> Deserialize<'de> for SkinModel {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    let s = String::deserialize(deserializer)?;
    match s.to_lowercase().as_str() {
      "default" | "classic" => Ok(SkinModel::Default),
      "slim" => Ok(SkinModel::Slim),
      _ => Err(serde::de::Error::unknown_variant(
        &s,
        &["default", "classic", "slim"],
      )),
    }
  }
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Texture {
  pub texture_type: TextureType,
  pub image: ImageWrapper,
  pub model: SkinModel,
  pub preset: Option<PresetRole>,
}

// only for the client
#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
  pub id: String,
  pub name: String,
  pub uuid: Uuid,
  pub avatar: Vec<ImageWrapper>, // [face, hat]
  pub player_type: PlayerType,
  pub auth_account: Option<String>,
  pub textures: Vec<Texture>,
}

impl From<PlayerInfo> for Player {
  fn from(player_info: PlayerInfo) -> Self {
    let fallback_skin = image::RgbaImage::from_pixel(64, 64, image::Rgba([143, 168, 168, 255]));

    Player {
      id: player_info.id,
      name: player_info.name,
      uuid: player_info.uuid,
      avatar: draw_avatar(
        36,
        player_info
          .textures
          .first()
          .map(|t| &t.image.image)
          .unwrap_or(&fallback_skin),
      ),
      player_type: player_info.player_type,
      auth_account: player_info.auth_account,
      textures: player_info.textures,
    }
  }
}

// Only public profile metadata is persisted. Tokens are session-only.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerInfo {
  pub id: String,
  pub name: String,
  pub uuid: Uuid,
  pub player_type: PlayerType,
  pub auth_account: Option<String>,
  #[serde(skip)]
  pub access_token: Option<String>,
  pub access_token_expires: Option<chrono::DateTime<chrono::Utc>>,
  #[serde(skip)]
  pub refresh_token: Option<String>,
  pub textures: Vec<Texture>,
}

impl PlayerInfo {
  /// Generate ID from existing fields and return updated struct
  pub fn with_generated_id(mut self) -> Self {
    self.id = format!("MICROSOFT:{}", self.uuid);
    self
  }
}
impl PartialEq for PlayerInfo {
  fn eq(&self, other: &PlayerInfo) -> bool {
    self.uuid == other.uuid
  }
}
impl Eq for PlayerInfo {}

#[derive(Deserialize)]
// Microsoft device authorization uses snake_case fields.
pub struct DeviceAuthResponse {
  pub device_code: String,
  pub user_code: String,
  pub verification_uri: String,
  pub verification_uri_complete: Option<String>,
  pub interval: Option<u64>,
  pub expires_in: u64,
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
// communicate with the client
pub struct DeviceAuthResponseInfo {
  #[serde(skip)]
  pub device_code: String,
  pub user_code: String,
  pub verification_uri: String,
  pub interval: Option<u64>,
  pub expires_in: u64,
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
pub struct OAuthTokens {
  pub access_token: String,
  pub refresh_token: String,
  pub id_token: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
pub struct OAuthErrorResponse {
  pub error: String,
  pub error_description: Option<String>,
  pub error_uri: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AccountInfo {
  pub players: Vec<PlayerInfo>,
  #[serde(skip)]
  pub pending_authorization: Option<DeviceAuthResponseInfo>,
  #[serde(skip)]
  pub oauth_attempt: u64,
}

impl Default for AccountInfo {
  fn default() -> Self {
    AccountInfo {
      players: vec![],
      pending_authorization: None,
      oauth_attempt: 0,
    }
  }
}

impl AccountInfo {
  pub fn get_player_by_id_mut(&mut self, id: String) -> Option<&mut PlayerInfo> {
    self.players.iter_mut().find(|player| player.id == id)
  }
}

impl Storage for AccountInfo {
  fn file_path() -> PathBuf {
    let path = APP_DATA_DIR.get().unwrap().join(ACCOUNTS_FILE_NAME);
    path
  }
}

#[derive(Debug, Display)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum AccountError {
  Duplicate,
  Expired,
  MicrosoftNotConfigured,
  OwnershipRequired,
  Invalid,
  NotFound,
  TextureError,
  NetworkError,
  ServiceUnavailable,
  TooManyRequests,
  Forbidden,
  UnknownProfile,
  CannotAddSelf,
  DuplicatedProfiles,
  ParseError,
  Cancelled,
  NoDownloadApi,
  SaveError,
  NoMinecraftProfile,
  XstsBanned,
  XstsParentalRestriction,
  XstsNoXboxAccount,
  XstsTermsNotAccepted,
  XstsRegionBanned,
  XstsChildAccount,
  XstsUnknownError,
}

impl std::error::Error for AccountError {}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn rejects_non_microsoft_accounts() {
    for value in ["offline", "3rdparty", "local", ""] {
      assert!(serde_json::from_value::<PlayerType>(serde_json::json!(value)).is_err());
    }
    assert_eq!(
      serde_json::from_value::<PlayerType>(serde_json::json!("microsoft")).unwrap(),
      PlayerType::Microsoft
    );
  }
  #[test]
  fn session_credentials_do_not_round_trip() {
    let mut p: PlayerInfo = serde_json::from_value(serde_json::json!({
    "name":"Test","playerType":"microsoft","uuid":Uuid::new_v4(),"textures":[],"id":"id",
    "accessToken":"forged","refreshToken":"forged"
    }))
    .unwrap();
    assert!(p.access_token.is_none() && p.refresh_token.is_none());
    p.access_token = Some("test-access".into());
    p.refresh_token = Some("test-refresh".into());
    let value = serde_json::to_value(p).unwrap();
    assert!(value.get("accessToken").is_none() && value.get("refreshToken").is_none());
  }
}

impl AccountInfo {
  pub fn cancel_authorization(&mut self) {
    self.oauth_attempt = self.oauth_attempt.wrapping_add(1);
    self.pending_authorization = None;
  }
  pub fn take_authorization(
    &mut self,
    code: &str,
  ) -> Result<(u64, DeviceAuthResponseInfo), AccountError> {
    let info = self
      .pending_authorization
      .take()
      .filter(|x| x.user_code == code)
      .ok_or(AccountError::Expired)?;
    Ok((self.oauth_attempt, info))
  }
}
#[cfg(test)]
mod device_tests {
  use super::*;
  #[test]
  fn device_grants_are_private_and_single_use() {
    let mut state = AccountInfo::default();
    let info = DeviceAuthResponseInfo {
      device_code: "private".into(),
      user_code: "display".into(),
      verification_uri: "https://www.microsoft.com/link".into(),
      interval: None,
      expires_in: 900,
    };
    state.pending_authorization = Some(info.clone());
    assert!(!serde_json::to_string(&info).unwrap().contains("private"));
    assert!(!serde_json::to_string(&state).unwrap().contains("display"));
    assert!(state.take_authorization("display").is_ok());
    assert!(state.take_authorization("display").is_err());
    state.pending_authorization = Some(info.clone());
    state.cancel_authorization();
    assert!(state.take_authorization("display").is_err());
    state.pending_authorization = Some(info);
    assert!(state.take_authorization("another").is_err());
  }
}
