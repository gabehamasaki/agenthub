//! A key cannot list its own permissions, so they are found by trying: a restricted key is
//! refused with `401 missing_permissions` on what it was not given.

use std::time::Duration;

use super::voice::VoiceError;

const API: &str = "https://api.elevenlabs.io";
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy)]
enum Probe {
    Get(&'static str),
    /// An empty request: a key that may call it fails the validation (4xx), one that may not is
    /// refused first. Nothing is generated, so nothing is charged.
    EmptyPost(&'static str),
}

/// What AgentHub uses: reading aloud, dictating and listing the voices to choose from.
const NEEDED: [(&str, Probe); 3] = [
    (
        "text_to_speech",
        Probe::EmptyPost("/v1/text-to-speech/JBFqnCBsd6RMkjVDRZzb"),
    ),
    ("speech_to_text", Probe::EmptyPost("/v1/speech-to-text")),
    ("voices_read", Probe::Get("/v2/voices")),
];

/// Read-only calls for permissions that AgentHub never needs. Writes cannot be tried without
/// side effects, so those are not checked.
const NOT_NEEDED: [(&str, &str); 6] = [
    ("user_read", "/v1/user"),
    ("speech_history_read", "/v1/history"),
    ("projects_read", "/v1/projects"),
    ("dubbing_read", "/v1/dubbing"),
    ("convai_read", "/v1/convai/agents"),
    (
        "pronunciation_dictionaries_read",
        "/v1/pronunciation-dictionaries",
    ),
];

#[derive(Debug, PartialEq, Eq)]
enum Access {
    Granted,
    Denied,
    InvalidKey,
    Unknown,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct KeyAudit {
    /// Needed by AgentHub and not granted.
    pub missing: Vec<&'static str>,
    /// Granted although AgentHub does not need them.
    pub extra: Vec<&'static str>,
}

pub async fn audit(api_key: String) -> Result<KeyAudit, VoiceError> {
    tokio::task::spawn_blocking(move || audit_blocking(&api_key))
        .await
        .map_err(|error| VoiceError::Cloud(error.to_string()))?
}

fn audit_blocking(api_key: &str) -> Result<KeyAudit, VoiceError> {
    let mut audit = KeyAudit::default();
    for (permission, probe) in NEEDED {
        match try_it(api_key, probe)? {
            Access::Granted => {}
            Access::Denied => audit.missing.push(permission),
            Access::InvalidKey => return Err(VoiceError::InvalidKey),
            Access::Unknown => {
                return Err(VoiceError::Cloud(format!(
                    "could not check the {permission} permission"
                )));
            }
        }
    }
    for (permission, path) in NOT_NEEDED {
        match try_it(api_key, Probe::Get(path))? {
            Access::Granted => audit.extra.push(permission),
            Access::InvalidKey => return Err(VoiceError::InvalidKey),
            Access::Denied | Access::Unknown => {}
        }
    }
    Ok(audit)
}

fn try_it(api_key: &str, probe: Probe) -> Result<Access, VoiceError> {
    let (status, body) = match probe {
        Probe::Get(path) => read(
            ureq::get(format!("{API}{path}"))
                .config()
                .http_status_as_error(false)
                .timeout_global(Some(TIMEOUT))
                .build()
                .header("xi-api-key", api_key)
                .call(),
        )?,
        Probe::EmptyPost(path) => read(
            ureq::post(format!("{API}{path}"))
                .config()
                .http_status_as_error(false)
                .timeout_global(Some(TIMEOUT))
                .build()
                .header("xi-api-key", api_key)
                .content_type("application/json")
                .send("{}"),
        )?,
    };
    Ok(classify(status, &body))
}

fn read(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<(u16, String), VoiceError> {
    let mut response = response.map_err(|error| VoiceError::Cloud(error.to_string()))?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().unwrap_or_default();
    Ok((status, body))
}

fn classify(status: u16, body: &str) -> Access {
    match status {
        200..=299 => Access::Granted,
        401 if body.contains("missing_permissions") => Access::Denied,
        401 | 403 => Access::InvalidKey,
        // A request that was understood well enough to be found invalid got past the permissions.
        400 | 422 => Access::Granted,
        _ => Access::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_successful_call_means_the_permission_is_granted() {
        assert_eq!(classify(200, "{}"), Access::Granted);
    }

    #[test]
    fn an_invalid_request_got_past_the_permissions() {
        assert_eq!(classify(422, "{\"detail\":[]}"), Access::Granted);
    }

    #[test]
    fn missing_permissions_are_told_apart_from_a_wrong_key() {
        let denied = r#"{"detail":{"status":"missing_permissions","message":"..."}}"#;
        let invalid = r#"{"detail":{"status":"invalid_api_key","message":"..."}}"#;
        assert_eq!(classify(401, denied), Access::Denied);
        assert_eq!(classify(401, invalid), Access::InvalidKey);
        assert_eq!(classify(403, ""), Access::InvalidKey);
    }

    #[test]
    fn anything_else_is_not_taken_as_a_verdict() {
        assert_eq!(classify(404, ""), Access::Unknown);
        assert_eq!(classify(429, ""), Access::Unknown);
        assert_eq!(classify(500, ""), Access::Unknown);
    }
}
