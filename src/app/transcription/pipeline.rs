use color_eyre::Result;
use tracing::debug;

use super::audio::{AudioMaterializer, load_normalized_audio};
use crate::cache::{
    CachedPlainTranscript, CachedTranscript, PlainTranscriptCacheEntry, TranscriptCacheEntry,
    load_cached_plain_transcript, load_cached_transcript, plain_transcript_cache_key,
    store_plain_transcript, store_transcript, transcript_cache_key,
};
use crate::cli::TranscriptionMode;
use crate::input::ResolvedMediaInput;
use crate::models::{diarizer, transcriber};
use crate::paths::AppPaths;
use crate::transcript::{from_dialog, render_transcript};
use dialogrs::DialogPipeline;

pub(crate) struct TranscriptionPipeline<'a> {
    app_paths: &'a AppPaths,
    force: bool,
    transcription_mode: TranscriptionMode,
}

impl<'a> TranscriptionPipeline<'a> {
    pub(crate) fn new(
        app_paths: &'a AppPaths,
        force: bool,
        transcription_mode: TranscriptionMode,
    ) -> Self {
        Self {
            app_paths,
            force,
            transcription_mode,
        }
    }

    pub(crate) fn transcribe_resolved_input(
        &self,
        resolved_input: &ResolvedMediaInput,
    ) -> Result<CachedTranscript> {
        let cache_key = transcript_cache_key(
            &resolved_input.source_key,
            self.transcription_mode.cache_key(),
        );
        debug!(
            "Checking transcript cache for source key {}",
            resolved_input.source_key
        );
        if let Some(cached_transcript) =
            load_cached_transcript(self.app_paths, &cache_key, self.force)?
        {
            debug!(
                "Transcript cache hit for source key {}",
                resolved_input.source_key
            );
            return Ok(cached_transcript);
        }
        debug!(
            "Transcript cache miss for source key {}",
            resolved_input.source_key
        );

        let cached_audio =
            AudioMaterializer::new(self.app_paths, self.force).materialize(resolved_input)?;
        let normalized_audio = load_normalized_audio(&cached_audio.audio_path)?;
        let (asr, config) = transcriber(self.app_paths, self.transcription_mode)?;
        let mut pipeline =
            DialogPipeline::new(asr, diarizer(self.app_paths)?).with_transcription_config(config);
        let dialog = pipeline.run(&normalized_audio)?;
        let (turns, words) = from_dialog(dialog.turns);
        let transcript = render_transcript(&turns);
        store_transcript(
            self.app_paths,
            TranscriptCacheEntry {
                cache_key: &cache_key,
                source_key: &resolved_input.source_key,
                display_name: &cached_audio.display_name,
                transcript: &transcript,
                turns: &turns,
                words: &words,
            },
        )?;

        Ok(CachedTranscript {
            display_name: cached_audio.display_name,
            source_key: resolved_input.source_key.clone(),
            transcript,
            turns,
            words,
        })
    }

    pub(crate) fn transcribe_plain_resolved_input(
        &self,
        resolved_input: &ResolvedMediaInput,
    ) -> Result<CachedPlainTranscript> {
        let cache_key = plain_transcript_cache_key(
            &resolved_input.source_key,
            self.transcription_mode.cache_key(),
        );
        debug!(
            "Checking plain transcript cache for source key {}",
            resolved_input.source_key
        );
        if let Some(cached_transcript) =
            load_cached_plain_transcript(self.app_paths, &cache_key, self.force)?
        {
            debug!(
                "Plain transcript cache hit for source key {}",
                resolved_input.source_key
            );
            return Ok(cached_transcript);
        }
        debug!(
            "Plain transcript cache miss for source key {}",
            resolved_input.source_key
        );

        if !self.force
            && let Some(cached_transcript) = self.load_structured_transcript(resolved_input)?
        {
            let transcript = cached_transcript
                .turns
                .iter()
                .map(|turn| turn.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            store_plain_transcript(
                self.app_paths,
                PlainTranscriptCacheEntry {
                    cache_key: &cache_key,
                    source_key: &cached_transcript.source_key,
                    display_name: &cached_transcript.display_name,
                    transcript: &transcript,
                },
            )?;
            return Ok(CachedPlainTranscript { transcript });
        }

        let cached_audio =
            AudioMaterializer::new(self.app_paths, self.force).materialize(resolved_input)?;
        let normalized_audio = load_normalized_audio(&cached_audio.audio_path)?;
        let (pipeline, config) = transcriber(self.app_paths, self.transcription_mode)?;
        let transcript = pipeline.run_with_config(&normalized_audio, &config)?.text;
        store_plain_transcript(
            self.app_paths,
            PlainTranscriptCacheEntry {
                cache_key: &cache_key,
                source_key: &resolved_input.source_key,
                display_name: &cached_audio.display_name,
                transcript: &transcript,
            },
        )?;

        Ok(CachedPlainTranscript { transcript })
    }

    fn load_structured_transcript(
        &self,
        resolved_input: &ResolvedMediaInput,
    ) -> Result<Option<CachedTranscript>> {
        let cache_key = transcript_cache_key(
            &resolved_input.source_key,
            self.transcription_mode.cache_key(),
        );
        load_cached_transcript(self.app_paths, &cache_key, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::MediaInputKind;
    use dialogrs::{Turn, Word};
    use std::fs;

    #[test]
    fn cached_dialog_produces_plain_text_without_audio() -> Result<()> {
        let paths = AppPaths {
            cache_dir: std::env::temp_dir().join(format!("smrze-dialog-{}", std::process::id())),
        };
        let input = ResolvedMediaInput {
            display_name: "meeting".into(),
            source_key: "meeting".into(),
            kind: MediaInputKind::LocalFile {
                path: paths.cache_dir.join("missing.wav"),
            },
        };
        let turn = |speaker: &str, text: &str, start: f64| Turn {
            speaker: Some(speaker.into()),
            start,
            end: start + 0.25,
            words: vec![Word {
                text: text.into(),
                start,
                end: start + 0.25,
                confidence: 0.9,
            }],
        };
        let (turns, words) = from_dialog(vec![
            turn("B", "Hello!", 0.0),
            turn("A", "Hi.", 1.0),
            turn("B", "Ready?", 2.0),
        ]);
        assert_eq!(
            turns.iter().map(|t| t.speaker.as_str()).collect::<Vec<_>>(),
            ["Speaker 1", "Speaker 2", "Speaker 1"]
        );
        assert_eq!(
            (&*words[2].word, words[2].start_ms, words[2].end_ms),
            ("Ready?", 2000, 2250)
        );
        store_transcript(
            &paths,
            TranscriptCacheEntry {
                cache_key: &transcript_cache_key("meeting", "vad"),
                source_key: "meeting",
                display_name: "meeting",
                transcript: &render_transcript(&turns),
                turns: &turns,
                words: &words,
            },
        )?;
        let pipeline = TranscriptionPipeline::new(&paths, false, TranscriptionMode::Vad);
        assert_eq!(
            pipeline.transcribe_plain_resolved_input(&input)?.transcript,
            "Hello! Hi. Ready?"
        );
        fs::remove_dir_all(paths.cache_dir)?;
        Ok(())
    }
}
