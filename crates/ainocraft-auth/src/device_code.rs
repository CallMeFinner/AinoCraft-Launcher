//! Microsoft OAuth 2.0 device-code flow (pure Rust).

use serde::{Deserialize, Serialize};

pub const DEVICE_CODE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
pub const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const DEFAULT_SCOPE: &str = "XboxLive.signin offline_access";

/// Environment variable (or build-time config) supplying the Azure
/// app registration client ID for AinoCraft.
pub const MICROSOFT_CLIENT_ID_ENV: &str = "AINOCRAFT_MSA_CLIENT_ID";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCodeResponse {
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    #[serde(default = "default_interval")]
    pub interval: u64,
    pub message: String,
}

fn default_interval() -> u64 {
    5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicrosoftToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: u64,
    pub token_type: String,
}

#[derive(Debug, Clone)]
pub enum TokenPollResult {
    Authorized(MicrosoftToken),
    Pending,
    SlowDown,
    Expired,
    Denied,
}

#[derive(Debug, Deserialize)]
struct OAuthErrorBody {
    error: String,
}

/// Start a Microsoft device-code sign-in session.
pub fn request_device_code(client_id: &str) -> Result<DeviceCodeResponse, String> {
    let response = ureq::post(DEVICE_CODE_URL)
        .send_form(&[("client_id", client_id), ("scope", DEFAULT_SCOPE)])
        .map_err(|e| format!("request device code: {e}"))?;
    let body = response
        .into_string()
        .map_err(|e| format!("read device code response: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("parse device code response: {e}"))
}

/// Poll Microsoft's token endpoint once using the `device_code`.
pub fn poll_for_token(client_id: &str, device_code: &str) -> Result<TokenPollResult, String> {
    let result = ureq::post(TOKEN_URL).send_form(&[
        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ("client_id", client_id),
        ("device_code", device_code),
    ]);

    match result {
        Ok(response) => {
            let body = response
                .into_string()
                .map_err(|e| format!("read token response: {e}"))?;
            let token: MicrosoftToken =
                serde_json::from_str(&body).map_err(|e| format!("parse token response: {e}"))?;
            Ok(TokenPollResult::Authorized(token))
        }
        Err(ureq::Error::Status(_code, response)) => {
            let body = response.into_string().unwrap_or_default();
            let err: OAuthErrorBody = serde_json::from_str(&body)
                .map_err(|e| format!("parse oauth error ({body}): {e}"))?;
            match err.error.as_str() {
                "authorization_pending" => Ok(TokenPollResult::Pending),
                "slow_down" => Ok(TokenPollResult::SlowDown),
                "expired_token" => Ok(TokenPollResult::Expired),
                "authorization_declined" => Ok(TokenPollResult::Denied),
                other => Err(format!("oauth error: {other}")),
            }
        }
        Err(e) => Err(format!("poll token failed: {e}")),
    }
}

/// Exchange a refresh token for a fresh Microsoft access token.
pub fn refresh_microsoft_token(
    client_id: &str,
    refresh_token: &str,
) -> Result<MicrosoftToken, String> {
    let response = ureq::post(TOKEN_URL)
        .send_form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh_token),
            ("scope", DEFAULT_SCOPE),
        ])
        .map_err(|e| format!("refresh microsoft token: {e}"))?;
    let body = response
        .into_string()
        .map_err(|e| format!("read refresh response: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("parse refresh response: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_device_code_response() {
        let json = r#"{
            "user_code": "ABCD-EFGH",
            "device_code": "dev123",
            "verification_uri": "https://www.microsoft.com/link",
            "expires_in": 900,
            "interval": 5,
            "message": "Go to microsoft.com/link"
        }"#;
        let parsed: DeviceCodeResponse = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.user_code, "ABCD-EFGH");
        assert_eq!(parsed.interval, 5);
    }
}
