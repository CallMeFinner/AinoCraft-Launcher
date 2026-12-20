//! Xbox Live -> XSTS -> Minecraft Java Edition authentication chain.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::store::AccountSession;

const XBL_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
const MC_ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";

#[derive(Debug, Clone)]
pub struct XblToken {
    pub token: String,
    pub user_hash: String,
}

#[derive(Debug, Clone)]
pub struct XstsToken {
    pub token: String,
    pub user_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct XboxAuthResponse {
    #[serde(rename = "Token")]
    token: String,
    #[serde(rename = "DisplayClaims")]
    display_claims: DisplayClaims,
}

#[derive(Debug, Deserialize)]
struct DisplayClaims {
    xui: Vec<XuiClaim>,
}

#[derive(Debug, Deserialize)]
struct XuiClaim {
    uhs: String,
}

#[derive(Debug, Deserialize)]
struct XstsErrorResponse {
    #[serde(rename = "XErr")]
    xerr: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct McLoginResponse {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct EntitlementsResponse {
    items: Vec<EntitlementItem>,
}

#[derive(Debug, Deserialize)]
struct EntitlementItem {
    name: String,
}

/// Human-readable explanation for documented Xbox XSTS `XErr` codes.
pub fn xsts_error_message(xerr: u64) -> &'static str {
    match xerr {
        2148916233 => "This Microsoft account does not have an Xbox profile yet.",
        2148916235 => "Xbox Live is not available in this account's country/region.",
        2148916236 | 2148916237 => "This account requires adult verification on Xbox Live.",
        2148916238 => "Child account must be added to a Microsoft Family by an adult.",
        _ => "Xbox Live authorization failed.",
    }
}

fn post_json(url: &str, payload: &serde_json::Value) -> Result<String, String> {
    let body = serde_json::to_string(payload).map_err(|e| format!("encode json: {e}"))?;
    match ureq::post(url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json")
        .send_string(&body)
    {
        Ok(resp) => resp
            .into_string()
            .map_err(|e| format!("read response: {e}")),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            if url == XSTS_AUTH_URL {
                if let Ok(parsed) = serde_json::from_str::<XstsErrorResponse>(&text) {
                    if let Some(xerr) = parsed.xerr {
                        return Err(format!("XSTS {xerr}: {}", xsts_error_message(xerr)));
                    }
                }
            }
            Err(format!("HTTP {code} from {url}: {text}"))
        }
        Err(e) => Err(format!("request to {url} failed: {e}")),
    }
}

/// Step 1: Exchange Microsoft access token for an Xbox Live token.
pub fn auth_xbl(ms_access_token: &str) -> Result<XblToken, String> {
    let payload = json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={ms_access_token}")
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });
    let text = post_json(XBL_AUTH_URL, &payload)?;
    let parsed: XboxAuthResponse =
        serde_json::from_str(&text).map_err(|e| format!("parse XBL response: {e}"))?;
    let user_hash = parsed
        .display_claims
        .xui
        .first()
        .map(|c| c.uhs.clone())
        .ok_or_else(|| "XBL response missing user hash".to_string())?;
    Ok(XblToken {
        token: parsed.token,
        user_hash,
    })
}

/// Step 2: Exchange Xbox Live token for an XSTS token scoped to Minecraft.
pub fn auth_xsts(xbl: &XblToken) -> Result<XstsToken, String> {
    let payload = json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl.token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });
    let text = post_json(XSTS_AUTH_URL, &payload)?;
    let parsed: XboxAuthResponse =
        serde_json::from_str(&text).map_err(|e| format!("parse XSTS response: {e}"))?;
    let user_hash = parsed
        .display_claims
        .xui
        .first()
        .map(|c| c.uhs.clone())
        .ok_or_else(|| "XSTS response missing user hash".to_string())?;
    Ok(XstsToken {
        token: parsed.token,
        user_hash,
    })
}

/// Step 3: Exchange XSTS token for a Minecraft Java Edition access token.
pub fn login_minecraft(xsts: &XstsToken) -> Result<String, String> {
    let payload = json!({
        "identityToken": format!("XBL3.0 x={};{}", xsts.user_hash, xsts.token)
    });
    let text = post_json(MC_LOGIN_URL, &payload)?;
    let parsed: McLoginResponse =
        serde_json::from_str(&text).map_err(|e| format!("parse MC login response: {e}"))?;
    Ok(parsed.access_token)
}

/// Step 4: Verify that the account owns Minecraft: Java Edition.
pub fn check_ownership(mc_access_token: &str) -> Result<bool, String> {
    let body = ureq::get(MC_ENTITLEMENTS_URL)
        .set("Authorization", &format!("Bearer {mc_access_token}"))
        .call()
        .map_err(|e| format!("check ownership: {e}"))?
        .into_string()
        .map_err(|e| format!("read entitlements: {e}"))?;
    let parsed: EntitlementsResponse =
        serde_json::from_str(&body).map_err(|e| format!("parse entitlements: {e}"))?;
    Ok(parsed
        .items
        .iter()
        .any(|i| i.name == "product_minecraft" || i.name == "game_minecraft"))
}

/// Step 5: Fetch the player's UUID and username.
pub fn fetch_profile(mc_access_token: &str) -> Result<MinecraftProfile, String> {
    let body = ureq::get(MC_PROFILE_URL)
        .set("Authorization", &format!("Bearer {mc_access_token}"))
        .call()
        .map_err(|e| format!("fetch profile: {e}"))?
        .into_string()
        .map_err(|e| format!("read profile: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("parse profile: {e}"))
}

/// Run the full XBL -> XSTS -> MC login -> ownership -> profile chain.
pub fn complete_minecraft_login(
    ms_access_token: &str,
    ms_refresh_token: Option<String>,
) -> Result<AccountSession, String> {
    let xbl = auth_xbl(ms_access_token)?;
    let xsts = auth_xsts(&xbl)?;
    let mc_token = login_minecraft(&xsts)?;
    if !check_ownership(&mc_token)? {
        return Err("This Microsoft account does not own Minecraft: Java Edition.".to_string());
    }
    let profile = fetch_profile(&mc_token)?;
    Ok(AccountSession {
        player_name: profile.name,
        player_uuid: profile.id,
        mc_access_token: mc_token,
        ms_refresh_token,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_xsts_errors() {
        assert!(xsts_error_message(2148916233).contains("Xbox profile"));
        assert!(xsts_error_message(2148916238).contains("Child account"));
    }

    #[test]
    fn parses_entitlements() {
        let json = r#"{"items":[{"name":"product_minecraft"},{"name":"game_minecraft"}]}"#;
        let parsed: EntitlementsResponse = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.items.len(), 2);
    }
}
