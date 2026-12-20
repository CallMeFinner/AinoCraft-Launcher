//! Microsoft account authentication for Minecraft: Java Edition.
//!
//! Uses OAuth 2.0 device-code flow so a user's password never
//! touches the app. No cracked/offline accounts are supported.

pub mod device_code;
pub mod minecraft;
pub mod store;

pub use device_code::{
    poll_for_token, refresh_microsoft_token, request_device_code, DeviceCodeResponse,
    MicrosoftToken, TokenPollResult, DEFAULT_SCOPE, MICROSOFT_CLIENT_ID_ENV,
};
pub use minecraft::{
    auth_xbl, auth_xsts, check_ownership, complete_minecraft_login, fetch_profile, login_minecraft,
    xsts_error_message, MinecraftProfile, XblToken, XstsToken,
};
pub use store::{AccountSession, AccountStore};
