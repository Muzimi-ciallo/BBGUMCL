pub const CLIENT_ID: &str = match option_env!("BBGUMCL_MICROSOFT_CLIENT_ID") {
  Some(id) => id,
  None => "",
};
pub static SCOPE: &str = "XboxLive.signin offline_access";
pub static DEVICE_AUTH_ENDPOINT: &str =
  "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
pub static FRIENDS_ENDPOINT: &str = "https://api.minecraftservices.com/friends";
pub static PRESENCE_ENDPOINT: &str = "https://api.minecraftservices.com/presence";
pub static PROFILE_ENDPOINT: &str = "https://api.minecraftservices.com/minecraft/profile";
pub static XSTS_AUTH_ENDPOINT: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
pub static MINECRAFT_TOKEN_ENDPOINT: &str =
  "https://api.minecraftservices.com/authentication/login_with_xbox";
pub static OAUTH_TOKEN_ENDPOINT: &str =
  "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
