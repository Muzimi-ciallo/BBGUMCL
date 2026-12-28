use crate::utils::fs::get_app_resource_filepath;
use crate::utils::image::load_image_from_dir;
use sjmcl_types::error::BGUMCLResult;
use tauri::AppHandle;

use crate::account::models::{PresetRole, SkinModel, Texture, TextureType};
pub fn load_preset_skin(app: &AppHandle, preset_role: PresetRole) -> BGUMCLResult<Vec<Texture>> {
  let model = if preset_role == PresetRole::Alex {
    SkinModel::Slim
  } else {
    SkinModel::Default
  };

  // Try to load the bundled preset skin PNG. If it is missing for any reason
  // (e.g. portable assets not extracted), fall back to a solid-color placeholder
  // for profiles without a custom skin.
  let texture_img = get_app_resource_filepath(app, &format!("assets/skins/{}.png", preset_role))
    .ok()
    .and_then(|path| load_image_from_dir(&path))
    .unwrap_or_else(|| image::RgbaImage::from_pixel(64, 64, image::Rgba([143, 168, 168, 255])));

  Ok(vec![Texture {
    texture_type: TextureType::Skin,
    image: texture_img.into(),
    model,
    preset: Some(preset_role),
  }])
}
