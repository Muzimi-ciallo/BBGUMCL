use base64::Engine;
use base64::engine::general_purpose;
use sjmcl_types::error::BGUMCLResult;
use std::str::FromStr;
use strum::IntoEnumIterator;
use tauri::AppHandle;

use crate::account::helpers::misc::fetch_image;
use crate::account::helpers::preset::load_preset_skin;
use crate::account::models::{AccountError, PresetRole, SkinModel, Texture, TextureType};

pub async fn friend_textures(
  app: &AppHandle,
  profile: &MinecraftProfile,
) -> BGUMCLResult<Vec<Texture>> {
  let mut textures: Vec<Texture> = vec![];

  if let Some(texture_info_base64) = profile
    .properties
    .as_ref()
    .and_then(|props| props.iter().find(|property| property.name == "textures"))
  {
    let texture_info = general_purpose::STANDARD
      .decode(texture_info_base64.value.clone())
      .map_err(|_| AccountError::ParseError)?
      .into_iter()
      .map(|b| b as char)
      .collect::<String>();

    if !texture_info.is_empty() {
      let texture_info_value: TextureInfo =
        serde_json::from_str(&texture_info).map_err(|_| AccountError::ParseError)?;

      for texture_type in TextureType::iter() {
        if let Some(skin) = texture_info_value.textures.get(&texture_type.to_string()) {
          textures.push(Texture {
            image: fetch_image(app, skin.url.clone()).await?,
            texture_type,
            model: skin
              .metadata
              .as_ref()
              .and_then(|metadata| metadata.get("model").cloned())
              .map(|model_str| SkinModel::from_str(&model_str).unwrap_or(SkinModel::Default))
              .unwrap_or_default(),
            preset: None,
          });
        }
      }
    }
  }

  if textures.is_empty() {
    // this player didn't have a texture, use preset Steve skin instead
    textures = load_preset_skin(app, PresetRole::Steve)?;
  }

  Ok(textures)
}
use std::collections::HashMap;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct MinecraftProfileProperty {
  pub name: String,
  pub value: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct MinecraftProfile {
  pub id: String,
  pub name: String,
  pub properties: Option<Vec<MinecraftProfileProperty>>,
}

structstruck::strike! {
  #[strikethrough[derive(serde::Deserialize, serde::Serialize)]]
  pub struct TextureInfo {
    pub textures: HashMap<String, pub struct {
      pub url: String,
      pub metadata: Option<HashMap<String, String>>,
    }>
  }
}
