use std::time::Duration;

use serde::Deserialize;

use super::voice::{VoiceError, wav};
use crate::domain::voice_settings::VoiceSettings;

const SPEECH_TO_TEXT_URL: &str = "https://api.elevenlabs.io/v1/speech-to-text";
const SPEECH_TO_TEXT_MODEL: &str = "scribe_v2";
const BOUNDARY: &str = "agenthub-elevenlabs-boundary";
const SPEECH_URL: &str = "https://api.elevenlabs.io/v1/text-to-speech";
const VOICES_URL: &str = "https://api.elevenlabs.io/v2/voices";
const SAMPLE_RATE: u32 = 16_000;
/// The speeds that ElevenLabs accepts are 0.7 to 1.2 times the normal pace.
const MIN_SPEED: f64 = 0.7;
const MAX_SPEED: f64 = 1.2;

#[derive(Deserialize)]
struct Transcript {
    text: String,
}

pub struct Voice {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
struct VoiceList {
    voices: Vec<StoredVoice>,
}

#[derive(Deserialize)]
struct StoredVoice {
    voice_id: String,
    name: String,
}

/// Reads the text in the chosen voice and returns an MP3 file.
pub async fn speak(
    api_key: String,
    settings: &VoiceSettings,
    text: &str,
) -> Result<Vec<u8>, VoiceError> {
    let url = format!("{SPEECH_URL}/{}", settings.elevenlabs_voice_id);
    let body = speech_body(settings, text);
    tokio::task::spawn_blocking(move || {
        let mut response = authorized(ureq::post(&url), &api_key)
            .content_type("application/json")
            .send(&body)
            .map_err(cloud_error)?;
        response
            .body_mut()
            .read_to_vec()
            .map_err(|error| VoiceError::Cloud(error.to_string()))
    })
    .await
    .map_err(|error| VoiceError::Cloud(error.to_string()))?
}

pub async fn list_voices(api_key: String) -> Result<Vec<Voice>, VoiceError> {
    tokio::task::spawn_blocking(move || {
        let mut response = authorized(ureq::get(VOICES_URL), &api_key)
            .call()
            .map_err(cloud_error)?;
        let list: VoiceList = serde_json::from_str(
            &response
                .body_mut()
                .read_to_string()
                .map_err(|error| VoiceError::Cloud(error.to_string()))?,
        )
        .map_err(|error| VoiceError::Cloud(error.to_string()))?;
        Ok(list
            .voices
            .into_iter()
            .map(|voice| Voice {
                id: voice.voice_id,
                name: voice.name,
            })
            .collect())
    })
    .await
    .map_err(|error| VoiceError::Cloud(error.to_string()))?
}

fn speech_body(settings: &VoiceSettings, text: &str) -> Vec<u8> {
    let mut body = serde_json::json!({
        "text": text,
        "model_id": settings.elevenlabs_model.api_id(),
    });
    if settings.elevenlabs_model.applies_speed() {
        let speed = (f64::from(settings.speed_percent) / 100.0).clamp(MIN_SPEED, MAX_SPEED);
        body["voice_settings"] = serde_json::json!({ "speed": speed });
    }
    body.to_string().into_bytes()
}

fn authorized<B>(request: ureq::RequestBuilder<B>, api_key: &str) -> ureq::RequestBuilder<B> {
    request.header("xi-api-key", api_key)
}

fn cloud_error(error: ureq::Error) -> VoiceError {
    match error {
        ureq::Error::StatusCode(401 | 403) => VoiceError::InvalidKey,
        error => VoiceError::Cloud(error.to_string()),
    }
}

/// Sends the recording to ElevenLabs Scribe. `audio` is mono, at 16 kHz.
pub async fn transcribe(
    api_key: String,
    audio: Vec<f32>,
    language: Option<String>,
) -> Result<String, VoiceError> {
    tokio::task::spawn_blocking(move || transcribe_blocking(&api_key, &audio, language.as_deref()))
        .await
        .map_err(|error| VoiceError::Cloud(error.to_string()))?
}

fn transcribe_blocking(
    api_key: &str,
    audio: &[f32],
    language: Option<&str>,
) -> Result<String, VoiceError> {
    let body = multipart_body(&recording_as_wav(audio), language);
    let mut response = ureq::post(SPEECH_TO_TEXT_URL)
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .header("xi-api-key", api_key)
        .content_type(format!("multipart/form-data; boundary={BOUNDARY}"))
        .send(&body)
        .map_err(cloud_error)?;
    let transcript: Transcript = serde_json::from_str(
        &response
            .body_mut()
            .read_to_string()
            .map_err(|error| VoiceError::Cloud(error.to_string()))?,
    )
    .map_err(|error| VoiceError::Cloud(error.to_string()))?;
    let text = transcript.text.trim();
    if text.is_empty() {
        return Err(VoiceError::NothingHeard);
    }
    Ok(text.to_owned())
}

fn recording_as_wav(audio: &[f32]) -> Vec<u8> {
    let samples: Vec<u8> = audio
        .iter()
        .flat_map(|sample| ((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes())
        .collect();
    wav(&samples, SAMPLE_RATE)
}

fn multipart_body(wav: &[u8], language: Option<&str>) -> Vec<u8> {
    let mut fields = vec![("model_id", SPEECH_TO_TEXT_MODEL)];
    if let Some(language) = language {
        fields.push(("language_code", language));
    }
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"recording.wav\"\r\nContent-Type: audio/wav\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(wav);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_carries_the_model_language_and_audio() {
        let body = multipart_body(b"AUDIO", Some("pt"));
        let text = String::from_utf8(body).unwrap();
        assert!(text.contains("name=\"model_id\"\r\n\r\nscribe_v2\r\n"));
        assert!(text.contains("name=\"language_code\"\r\n\r\npt\r\n"));
        assert!(
            text.contains("filename=\"recording.wav\"\r\nContent-Type: audio/wav\r\n\r\nAUDIO\r\n")
        );
        assert!(text.ends_with(&format!("--{BOUNDARY}--\r\n")));
    }

    #[test]
    fn automatic_language_is_left_out() {
        let text = String::from_utf8(multipart_body(b"", None)).unwrap();
        assert!(!text.contains("language_code"));
    }

    #[test]
    fn the_speed_is_sent_only_to_models_that_apply_it() {
        let mut settings = VoiceSettings {
            speed_percent: 200,
            ..VoiceSettings::default()
        };
        let body: serde_json::Value =
            serde_json::from_slice(&speech_body(&settings, "oi")).unwrap();
        assert_eq!(body["model_id"], "eleven_v4");
        assert!(body.get("voice_settings").is_none());

        settings.elevenlabs_model = crate::domain::voice_settings::ElevenLabsModel::FlashV2_5;
        let body: serde_json::Value =
            serde_json::from_slice(&speech_body(&settings, "oi")).unwrap();
        assert_eq!(body["voice_settings"]["speed"], 1.2);
    }

    #[test]
    fn the_recording_becomes_a_16_bit_wav() {
        let wav = recording_as_wav(&[0.0, 1.0, -1.0]);
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(wav.len(), 44 + 3 * 2);
    }
}
