use serde_json::{Value, json};
use sjmcl_types::error::BGUMCLResult;
use std::ops::Add;
use std::str::FromStr;
use tauri::{AppHandle, Manager};

use tauri_plugin_http::reqwest;
use uuid::Uuid;

use crate::account::helpers::microsoft::constants::{
  CLIENT_ID, DEVICE_AUTH_ENDPOINT, MINECRAFT_TOKEN_ENDPOINT, OAUTH_TOKEN_ENDPOINT,
  PROFILE_ENDPOINT, SCOPE, XSTS_AUTH_ENDPOINT,
};
use crate::account::helpers::microsoft::models::{
  MinecraftProfile, XstsErrorResponse, XstsResponse,
};
use crate::account::helpers::misc::{self, fetch_image, oauth_polling};
use crate::account::helpers::preset::load_preset_skin;
use crate::account::models::{
  AccountError, DeviceAuthResponse, DeviceAuthResponseInfo, OAuthTokens, PlayerInfo, PlayerType,
  PresetRole, SkinModel, Texture, TextureType,
};

pub async fn device_authorization(app: &AppHandle) -> BGUMCLResult<DeviceAuthResponseInfo> {
  require_config()?;
  let client = app.state::<reqwest::Client>();
  let response = client
    .post(DEVICE_AUTH_ENDPOINT)
    .form(&[("client_id", CLIENT_ID), ("scope", SCOPE)])
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<DeviceAuthResponse>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let device_code = response.device_code;
  let user_code = response.user_code;
  let verification_uri = response
    .verification_uri_complete
    .unwrap_or(response.verification_uri);
  let interval = response.interval;
  let expires_in = response.expires_in;

  Ok(DeviceAuthResponseInfo {
    device_code,
    user_code,
    verification_uri,
    interval,
    expires_in,
  })
}

async fn fetch_xbl_token(app: &AppHandle, microsoft_token: String) -> BGUMCLResult<String> {
  let client = app.state::<reqwest::Client>();

  let response = client
    .post("https://user.auth.xboxlive.com/user/authenticate")
    .body(
      json!({
        "Properties": {
          "AuthMethod": "RPS",
          "SiteName": "user.auth.xboxlive.com",
          "RpsTicket": format!("d={}", microsoft_token)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
      })
      .to_string(),
    )
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<Value>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  Ok(response["Token"].as_str().unwrap_or("").to_string())
}

async fn fetch_xsts_token(app: &AppHandle, xbl_token: String) -> BGUMCLResult<(String, String)> {
  let client = app.state::<reqwest::Client>();

  let response = client
    .post(XSTS_AUTH_ENDPOINT)
    .body(
      json!({
        "Properties": {
          "SandboxId": "RETAIL",
          "UserTokens": [
            xbl_token
          ]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
      })
      .to_string(),
    )
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  // ref: https://github.com/PrismarineJS/prismarine-auth/blob/b795199dc5fa26059655bb1bc91c7f7f2733b232/src/common/Constants.js#L51
  if !response.status().is_success() {
    let err_body = response
      .json::<XstsErrorResponse>()
      .await
      .map_err(|_| AccountError::ParseError)?;
    return Err(
      match err_body.x_err {
        2148916227 => AccountError::XstsBanned,
        2148916229 | 2148916237 => AccountError::XstsParentalRestriction,
        2148916233 => AccountError::XstsNoXboxAccount,
        2148916234 => AccountError::XstsTermsNotAccepted,
        2148916235 => AccountError::XstsRegionBanned,
        2148916236 | 2148916238 | 2148916239 => AccountError::XstsChildAccount,
        _ => AccountError::XstsUnknownError,
      }
      .into(),
    );
  }

  let xsts_response = response
    .json::<XstsResponse>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let xsts_userhash = xsts_response
    .display_claims
    .xui
    .first()
    .map(|xui| xui.uhs.clone())
    .ok_or(AccountError::ParseError)?;

  Ok((xsts_userhash, xsts_response.token))
}

async fn fetch_minecraft_token(
  app: &AppHandle,
  xsts_userhash: String,
  xsts_token: String,
) -> BGUMCLResult<(String, chrono::DateTime<chrono::Utc>)> {
  let client = app.state::<reqwest::Client>();

  let response: Value = client
    .post(MINECRAFT_TOKEN_ENDPOINT)
    .json(&serde_json::json!({
      "identityToken": format!("XBL3.0 x={};{}", xsts_userhash, xsts_token),
    }))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<Value>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let access_token = response["access_token"]
    .as_str()
    .filter(|s| !s.is_empty())
    .ok_or(AccountError::Invalid)?
    .to_string();
  let expires_in = chrono::Utc::now().add(chrono::Duration::seconds(
    response["expires_in"].as_i64().unwrap_or(3600), // 1 hour default if no expires_in is provided
  ));
  Ok((access_token, expires_in))
}

pub async fn fetch_minecraft_profile(
  app: &AppHandle,
  minecraft_token: String,
) -> BGUMCLResult<MinecraftProfile> {
  let client = app.state::<reqwest::Client>();

  let response = client
    .get(PROFILE_ENDPOINT)
    .header("Authorization", format!("Bearer {}", minecraft_token))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  if !response.status().is_success() {
    return Err(AccountError::NoMinecraftProfile.into());
  }
  Ok(
    response
      .json::<MinecraftProfile>()
      .await
      .map_err(|_| AccountError::NoMinecraftProfile)?,
  )
}

async fn parse_profile(app: &AppHandle, tokens: &OAuthTokens) -> BGUMCLResult<PlayerInfo> {
  let xbl_token = fetch_xbl_token(app, tokens.access_token.clone()).await?;
  let (xsts_userhash, xsts_token) = fetch_xsts_token(app, xbl_token).await?;
  let (minecraft_token, minecraft_token_expires_in) =
    fetch_minecraft_token(app, xsts_userhash, xsts_token).await?;
  check_ownership(app, &minecraft_token).await?;
  let profile = fetch_minecraft_profile(app, minecraft_token.clone()).await?;

  let mut textures = vec![];
  if let Some(skins) = &profile.skins {
    for skin in skins {
      if skin.state == "ACTIVE" {
        textures.push(Texture {
          texture_type: TextureType::Skin,
          image: fetch_image(app, skin.url.clone()).await?,
          model: skin.variant.clone().unwrap_or_default(),
          preset: None,
        });
      }
    }
  }
  if let Some(capes) = &profile.capes {
    for cape in capes {
      if cape.state == "ACTIVE" {
        textures.push(Texture {
          texture_type: TextureType::Cape,
          image: fetch_image(app, cape.url.clone()).await?,
          model: SkinModel::Default,
          preset: None,
        });
      }
    }
  }

  if textures.is_empty() {
    // this player didn't have a texture, use preset Steve skin instead
    textures = load_preset_skin(app, PresetRole::Steve)?;
  }

  Ok(
    PlayerInfo {
      id: "".to_string(),
      uuid: Uuid::from_str(&profile.id).map_err(|_| AccountError::ParseError)?,
      name: profile.name.clone(),
      player_type: PlayerType::Microsoft,
      auth_account: Some(profile.name.clone()),
      access_token: Some(minecraft_token.clone()),
      access_token_expires: Some(minecraft_token_expires_in),
      refresh_token: Some(tokens.refresh_token.clone()),
      textures,
    }
    .with_generated_id(),
  )
}

pub async fn login(app: &AppHandle, auth_info: DeviceAuthResponseInfo) -> BGUMCLResult<PlayerInfo> {
  require_config()?;
  let client = app.state::<reqwest::Client>();
  let state = app.state::<std::sync::Mutex<crate::account::models::AccountInfo>>();
  let (attempt, auth_info) = state.lock()?.take_authorization(&auth_info.user_code)?;
  let sender = client.post(OAUTH_TOKEN_ENDPOINT).form(&[
    ("client_id", CLIENT_ID),
    ("device_code", &auth_info.device_code),
    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
  ]);
  let tokens = oauth_polling(app, sender, auth_info, attempt).await?;
  let player = parse_profile(app, &tokens).await?;
  if state.lock()?.oauth_attempt != attempt {
    return Err(AccountError::Cancelled.into());
  }
  Ok(player)
}

pub async fn refresh(app: &AppHandle, player: &PlayerInfo) -> BGUMCLResult<PlayerInfo> {
  require_config()?;
  let client = app.state::<reqwest::Client>();

  if player.player_type != PlayerType::Microsoft
    || player
      .refresh_token
      .as_deref()
      .unwrap_or_default()
      .is_empty()
  {
    return Err(AccountError::Expired.into());
  }
  let token_response = client
    .post(OAUTH_TOKEN_ENDPOINT)
    .form(&[
      ("client_id", CLIENT_ID),
      (
        "refresh_token",
        player.refresh_token.clone().unwrap_or_default().as_str(),
      ),
      ("grant_type", "refresh_token"),
    ])
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  if !token_response.status().is_success() {
    return Err(AccountError::Expired)?;
  }

  let tokens: OAuthTokens = token_response
    .json()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let mut refreshed_player = parse_profile(app, &tokens).await?;
  // Retain the internal player ID so a profile rename does not invalidate selected_player_id (#1350).
  if refreshed_player.uuid != player.uuid {
    return Err(AccountError::Invalid.into());
  }
  refreshed_player.id = player.id.clone();
  Ok(refreshed_player)
}

pub async fn validate(app: &AppHandle, player: &PlayerInfo) -> BGUMCLResult<bool> {
  let access_token = match get_access_token(app, player).await {
    Ok(access_token) => access_token,
    Err(error) if error == AccountError::Expired.into() => return Ok(false),
    Err(error) => return Err(error),
  };
  let status = validate_access_token(app, &access_token).await?;

  if status == reqwest::StatusCode::UNAUTHORIZED {
    let current_player = misc::get_player_by_id(app, &player.id)?.ok_or(AccountError::NotFound)?;
    let refreshed_player = match refresh(app, &current_player).await {
      Ok(refreshed_player) => refreshed_player,
      Err(error) if error == AccountError::Expired.into() => return Ok(false),
      Err(error) => return Err(error),
    };
    let access_token = refreshed_player
      .access_token
      .clone()
      .ok_or(AccountError::Invalid)?;
    misc::update_player_by_id(app, &player.id, refreshed_player)?;

    return Ok(
      validate_access_token(app, &access_token)
        .await?
        .is_success(),
    );
  }

  Ok(status.is_success())
}

async fn validate_access_token(
  app: &AppHandle,
  access_token: &str,
) -> BGUMCLResult<reqwest::StatusCode> {
  let client = app.state::<reqwest::Client>();
  let response = client
    .get(PROFILE_ENDPOINT)
    .header("Authorization", format!("Bearer {access_token}"))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  Ok(response.status())
}

/// Returns the access token for the player, refreshing it if necessary.
pub async fn get_access_token(app: &AppHandle, player: &PlayerInfo) -> BGUMCLResult<String> {
  require_config()?;
  if player.player_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }

  let need_refresh = player.access_token.is_none()
    || player
      .access_token_expires
      .map(|x| x <= chrono::Utc::now())
      .unwrap_or(true);

  if need_refresh {
    let refreshed_player = refresh(app, player).await?;
    let access_token = refreshed_player
      .access_token
      .clone()
      .ok_or(AccountError::Invalid)?;
    misc::update_player_by_id(app, &player.id, refreshed_player)?;

    Ok(access_token)
  } else {
    Ok(player.access_token.clone().ok_or(AccountError::Invalid)?)
  }
}

fn valid_client_id(id: &str) -> bool {
  Uuid::parse_str(id)
    .is_ok_and(|x| !x.is_nil() && x.hyphenated().to_string().eq_ignore_ascii_case(id))
}
pub fn configured() -> bool {
  valid_client_id(CLIENT_ID)
}
fn require_config() -> BGUMCLResult<()> {
  if !configured() {
    return Err(AccountError::MicrosoftNotConfigured.into());
  }
  Ok(())
}

#[derive(serde::Deserialize)]
struct Entitlements {
  items: Vec<Entitlement>,
}
#[derive(serde::Deserialize)]
struct Entitlement {
  name: String,
}
fn grants_java(response: &Entitlements) -> bool {
  response
    .items
    .iter()
    .any(|item| matches!(item.name.as_str(), "game_minecraft" | "product_minecraft"))
}

async fn check_ownership(app: &AppHandle, token: &str) -> BGUMCLResult<()> {
  let response = app
    .state::<reqwest::Client>()
    .get("https://api.minecraftservices.com/entitlements/mcstore")
    .bearer_auth(token)
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;
  if !response.status().is_success() {
    return Err(AccountError::ServiceUnavailable.into());
  }
  let items = response
    .json::<Entitlements>()
    .await
    .map_err(|_| AccountError::ParseError)?;
  if !grants_java(&items) {
    return Err(AccountError::OwnershipRequired.into());
  }
  Ok(())
}

fn matches_profile(uuid: Uuid, profile: &MinecraftProfile) -> bool {
  !profile.name.trim().is_empty() && !uuid.is_nil() && Uuid::parse_str(&profile.id) == Ok(uuid)
}

// A launch uses the exact token and identity verified here, never a UI-supplied profile.
pub async fn authorize_launch(app: &AppHandle, expected: &PlayerInfo) -> BGUMCLResult<PlayerInfo> {
  require_config()?;
  let mut player = misc::get_selected_player_info(app)?;
  if player.player_type != PlayerType::Microsoft
    || expected.player_type != PlayerType::Microsoft
    || player.id != expected.id
    || player.uuid != expected.uuid
  {
    return Err(AccountError::Invalid.into());
  }
  let token = get_access_token(app, &player).await?;
  check_ownership(app, &token).await?;
  let profile = fetch_minecraft_profile(app, token.clone()).await?;
  if !matches_profile(player.uuid, &profile) || misc::get_selected_player_info(app)?.id != player.id
  {
    return Err(AccountError::Invalid.into());
  }
  player.name = profile.name;
  player.access_token = Some(token);
  Ok(player)
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn rejects_unconfigured_client() {
    if CLIENT_ID.is_empty() {
      assert!(require_config().is_err());
    }
    for id in ["", "placeholder", "00000000-0000-0000-0000-000000000000"] {
      assert!(!valid_client_id(id));
    }
    assert!(valid_client_id(&Uuid::new_v4().to_string()));
  }
  #[test]
  fn checks_java_products_only() {
    for (name, ok) in [
      ("game_minecraft", true),
      ("product_minecraft", true),
      ("game_minecraft_dungeons", false),
      ("cape", false),
      ("", false),
    ] {
      assert_eq!(
        grants_java(&Entitlements {
          items: vec![Entitlement { name: name.into() }]
        }),
        ok
      );
    }
    assert!(!grants_java(&Entitlements { items: vec![] }));
    assert!(serde_json::from_str::<Entitlements>("{}").is_err());
  }
  #[test]
  fn requires_matching_profile() {
    let uuid = Uuid::new_v4();
    let mut profile = MinecraftProfile {
      id: uuid.simple().to_string(),
      name: "Player".into(),
      skins: None,
      capes: None,
    };
    assert!(matches_profile(uuid, &profile));
    assert!(!matches_profile(Uuid::new_v4(), &profile));
    profile.name.clear();
    assert!(!matches_profile(uuid, &profile));
  }
}
