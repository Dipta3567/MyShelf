//! Reading aloud with the voices that are installed in Windows. Nothing leaves the PC.
//! The result is ordinary sound data plus the time of every word, so the reader can play it at
//! any speed and highlight the word that is being spoken.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub lang: String,
}

/// Times are in units of 100 nanoseconds, as Windows gives them and as the reader wants them.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Word {
    pub offset: i64,
    pub duration: i64,
    pub text: String,
}

#[derive(Debug)]
pub struct Speech {
    pub wav: Vec<u8>,
    pub words: Vec<Word>,
}

/// Longer texts are refused. The reader asks for one sentence at a time.
pub const LONGEST_TEXT: usize = 20_000;

impl Speech {
    /// One block for the screen: length of the word list (4 bytes), the word list, the sound.
    pub fn packed(&self) -> Result<Vec<u8>, String> {
        let words = serde_json::to_vec(&self.words).map_err(|e| e.to_string())?;
        let length = u32::try_from(words.len()).map_err(|e| e.to_string())?;
        let mut all = Vec::with_capacity(4 + words.len() + self.wav.len());
        all.extend_from_slice(&length.to_le_bytes());
        all.extend_from_slice(&words);
        all.extend_from_slice(&self.wav);
        Ok(all)
    }
}

/// The voices of Windows end the whole program when several threads use them at once. Whoever uses
/// them keeps this until all its Windows objects are gone. It guards no data, so a panic in another
/// sentence is no reason to stop speaking.
#[cfg(windows)]
fn my_turn() -> std::sync::MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(windows)]
pub fn installed() -> Result<Vec<Voice>, String> {
    use windows::Media::SpeechSynthesis::SpeechSynthesizer;
    let _turn = my_turn();
    let list = || -> windows::core::Result<Vec<Voice>> {
        SpeechSynthesizer::AllVoices()?
            .into_iter()
            .map(|v| {
                Ok(Voice {
                    id: v.Id()?.to_string(),
                    name: v.DisplayName()?.to_string(),
                    lang: v.Language()?.to_string(),
                })
            })
            .collect()
    };
    list().map_err(|e| e.message())
}

#[cfg(windows)]
pub fn speak(voice: &str, text: &str, pitch: f64) -> Result<Speech, String> {
    use windows::core::{Interface, HSTRING};
    use windows::Media::Core::SpeechCue;
    use windows::Media::SpeechSynthesis::SpeechSynthesizer;
    use windows::Storage::Streams::DataReader;
    if text.len() > LONGEST_TEXT {
        return Err("The text is too long to be spoken at once".into());
    }
    let _turn = my_turn();
    let make = || -> windows::core::Result<Option<Speech>> {
        let Some(chosen) = SpeechSynthesizer::AllVoices()?
            .into_iter()
            .find(|v| v.Id().is_ok_and(|id| id == voice))
        else {
            return Ok(None);
        };
        let synthesizer = SpeechSynthesizer::new()?;
        synthesizer.SetVoice(&chosen)?;
        let options = synthesizer.Options()?;
        options.SetIncludeWordBoundaryMetadata(true)?;
        options.SetAudioPitch(pitch.clamp(0.0, 2.0))?;
        let stream = synthesizer.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.get()?;

        let mut words = Vec::new();
        for track in stream.TimedMetadataTracks()? {
            for cue in track.Cues()? {
                let cue: SpeechCue = cue.cast()?;
                words.push(Word {
                    offset: cue.StartTime()?.Duration,
                    duration: cue.Duration()?.Duration,
                    text: cue.Text()?.to_string(),
                });
            }
        }
        words.sort_by_key(|w| w.offset);
        // Windows often gives no length for a word. It then lasts until the next one starts.
        for i in 0..words.len() {
            if words[i].duration <= 0 {
                let next = words.get(i + 1).map_or(words[i].offset + 5_000_000, |n| n.offset);
                words[i].duration = (next - words[i].offset).max(0);
            }
        }

        let length = u32::try_from(stream.Size()?).unwrap_or(u32::MAX);
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(length)?.get()?;
        let mut wav = vec![0; length as usize];
        reader.ReadBytes(&mut wav)?;
        Ok(Some(Speech { wav, words }))
    };
    make()
        .map_err(|e| e.message())?
        .ok_or_else(|| "This voice is not installed any more".into())
}

#[cfg(not(windows))]
pub fn installed() -> Result<Vec<Voice>, String> { Ok(Vec::new()) }

#[cfg(not(windows))]
pub fn speak(_voice: &str, _text: &str, _pitch: f64) -> Result<Speech, String> {
    Err("Only Windows has these voices".into())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_windows_voice_gives_sound_and_the_time_of_every_word() {
        let voices = installed().unwrap();
        let Some(voice) = voices.iter().find(|v| v.lang.starts_with("en")) else {
            eprintln!("SKIPPED: no English voice is installed");
            return;
        };
        let speech = speak(&voice.id, "The quiet river runs north.", 1.0).unwrap();
        assert_eq!(&speech.wav[..4], b"RIFF");
        assert!(speech.wav.len() > 20_000, "{} bytes", speech.wav.len());
        let words: Vec<_> = speech.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(words, ["The", "quiet", "river", "runs", "north"]);
        assert!(speech.words.windows(2).all(|w| w[0].offset < w[1].offset));
        assert!(speech.words.iter().all(|w| w.duration > 0), "{:?}", speech.words);

        let packed = speech.packed().unwrap();
        let length = u32::from_le_bytes(packed[..4].try_into().unwrap()) as usize;
        assert_eq!(&packed[4 + length..8 + length], b"RIFF");
    }

    /// The reader prepares several sentences ahead. Windows ended the whole program when it had to
    /// make them at the same time (exit code 0xC0000409), which no test of one sentence shows.
    #[test]
    fn many_sentences_at_the_same_time_do_not_end_the_program() {
        let voices = installed().unwrap();
        let Some(voice) = voices.iter().find(|v| v.lang.starts_with("en")) else {
            eprintln!("SKIPPED: no English voice is installed");
            return;
        };
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let id = &voice.id;
                scope.spawn(move || {
                    for i in 0..60 {
                        let text = format!("Boat {thread} came home on evening {i}, and the harbour was quiet.");
                        let speech = speak(id, &text, 1.0).unwrap();
                        assert_eq!(speech.words.first().map(|w| w.text.as_str()), Some("Boat"));
                    }
                });
            }
        });
    }

    #[test]
    fn unknown_voices_and_endless_texts_are_refused() {
        assert!(speak("no such voice", "Hello", 1.0).is_err());
        assert!(speak("any", &"a".repeat(LONGEST_TEXT + 1), 1.0).is_err());
    }
}
