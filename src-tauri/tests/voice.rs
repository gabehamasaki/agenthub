//! Downloads the models and runs both engines, so it is left out of the usual run:
//! `AGENTHUB_VOICE_DIR=<folder> cargo test --test voice -- --ignored`. Files already in the
//! folder are kept.

use std::path::PathBuf;

use agenthub_lib::{
    application::ports::Speech,
    domain::{
        voice::{Speaker, Voice},
        voice_settings::DictationModel,
    },
    infrastructure::voice::{VoiceKit, VoicePart},
};

/// Whisper takes mono audio at 16 kHz; the voices speak at 16 or 22.05 kHz.
fn as_whisper_audio(wav: &[u8]) -> Vec<f32> {
    let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap()) as usize;
    let samples: Vec<f32> = wav[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|sample| f32::from(i16::from_le_bytes(*sample)) / 32768.0)
        .collect();
    let length = samples.len() * 16_000 / rate;
    (0..length)
        .map(|index| samples[index * rate / 16_000])
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "downloads about 750 MB"]
async fn what_an_agent_says_can_be_dictated_back() {
    let folder = PathBuf::from(std::env::var("AGENTHUB_VOICE_DIR").unwrap());
    let kit = VoiceKit::new(folder);
    let parts = [
        VoicePart::Dictation(DictationModel::Small),
        VoicePart::Engine,
        VoicePart::Speaker(Speaker::Faber),
        VoicePart::Speaker(Speaker::Edresson),
    ];
    kit.install(&parts, |_| {}).await.unwrap();
    assert_eq!(kit.missing(&parts), []);

    let sentence = "Oi, eu sou a Nina. Terminei os testes do jogo.";
    for voice in [Voice::Faber, Voice::FaberHigh] {
        let wav = kit.read_aloud(sentence, voice, 100).await.unwrap();
        let heard = kit
            .transcribe(
                DictationModel::Small,
                Some("pt".into()),
                as_whisper_audio(&wav),
            )
            .await
            .unwrap();
        assert!(heard.contains("Terminei os testes"), "{voice:?}: {heard}");
    }
    let normal = kit.read_aloud(sentence, Voice::Faber, 100).await.unwrap();
    let high = kit
        .read_aloud(sentence, Voice::FaberHigh, 100)
        .await
        .unwrap();
    let rate = |wav: &[u8]| u32::from_le_bytes(wav[24..28].try_into().unwrap());
    assert_eq!((rate(&normal), rate(&high)), (22_050, 28_224));
    let seconds = |wav: &[u8]| (wav.len() - 44) as f64 / f64::from(rate(wav) * 2);
    assert!((seconds(&normal) - seconds(&high)).abs() < 0.4);

    let silence = vec![0.0; 16_000 * 2];
    assert!(
        kit.transcribe(DictationModel::Small, Some("pt".into()), silence)
            .await
            .is_err()
    );
}
