use color_eyre::{Result, eyre::Context};
use serde::{Deserialize, Serialize};
use std::fs;

use crate::paths::AppPaths;
use crate::speakers::SpeakerTurn;
use crate::transcript::TranscriptWord;
use crate::utils::{hash_string, now_millis_u64};

use super::access::load_cache_entry;
use super::support::{
    CacheSpec, MANIFEST_FILE_NAME, cache_file_path, ensure_cache_entry_dir, load_manifest,
    write_json_file, write_manifest, write_text_file,
};

pub(crate) const TRANSCRIPT_CACHE_SPEC: CacheSpec = CacheSpec::new(
    "transcripts",
    std::time::Duration::from_secs(30 * 24 * 60 * 60),
);

#[derive(Debug, Clone)]
pub struct CachedTranscript {
    pub display_name: String,
    pub source_key: String,
    pub transcript: String,
    pub turns: Vec<SpeakerTurn>,
    pub words: Vec<TranscriptWord>,
}

#[derive(Debug, Clone)]
pub struct CachedPlainTranscript {
    pub transcript: String,
}

#[derive(Debug, Clone)]
pub struct TranscriptCacheEntry<'a> {
    pub cache_key: &'a str,
    pub source_key: &'a str,
    pub display_name: &'a str,
    pub transcript: &'a str,
    pub turns: &'a [SpeakerTurn],
    pub words: &'a [TranscriptWord],
}

#[derive(Debug, Clone)]
pub struct PlainTranscriptCacheEntry<'a> {
    pub cache_key: &'a str,
    pub source_key: &'a str,
    pub display_name: &'a str,
    pub transcript: &'a str,
}

#[derive(Debug, Serialize, Deserialize)]
struct TranscriptManifest {
    created_at_ms: u64,
    source_key: String,
    display_name: String,
    transcript_hash: String,
    transcript_file_name: String,
    turns_file_name: String,
    words_file_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PlainTranscriptManifest {
    created_at_ms: u64,
    source_key: String,
    display_name: String,
    transcript_hash: String,
    transcript_file_name: String,
}

pub(crate) fn load_transcript(
    app_paths: &AppPaths,
    cache_key: &str,
) -> Result<Option<CachedTranscript>> {
    let Some(manifest) =
        load_manifest::<TranscriptManifest>(app_paths, &TRANSCRIPT_CACHE_SPEC, cache_key)?
    else {
        return Ok(None);
    };

    let transcript_path = cache_file_path(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        &manifest.transcript_file_name,
    );
    let turns_path = cache_file_path(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        &manifest.turns_file_name,
    );
    let words_path = cache_file_path(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        &manifest.words_file_name,
    );
    if !transcript_path.exists() || !turns_path.exists() || !words_path.exists() {
        return Ok(None);
    }

    let transcript = fs::read_to_string(&transcript_path)
        .with_context(|| format!("failed to read {}", transcript_path.display()))?;
    let turns = serde_json::from_reader(
        fs::File::open(&turns_path)
            .with_context(|| format!("failed to open {}", turns_path.display()))?,
    )
    .with_context(|| format!("failed to parse {}", turns_path.display()))?;
    let words = serde_json::from_reader(
        fs::File::open(&words_path)
            .with_context(|| format!("failed to open {}", words_path.display()))?,
    )
    .with_context(|| format!("failed to parse {}", words_path.display()))?;

    Ok(Some(CachedTranscript {
        display_name: manifest.display_name,
        source_key: manifest.source_key,
        transcript,
        turns,
        words,
    }))
}

pub(crate) fn load_plain_transcript(
    app_paths: &AppPaths,
    cache_key: &str,
) -> Result<Option<CachedPlainTranscript>> {
    let Some(manifest) =
        load_manifest::<PlainTranscriptManifest>(app_paths, &TRANSCRIPT_CACHE_SPEC, cache_key)?
    else {
        return Ok(None);
    };

    let transcript_path = cache_file_path(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        &manifest.transcript_file_name,
    );
    if !transcript_path.exists() {
        return Ok(None);
    }

    let transcript = fs::read_to_string(&transcript_path)
        .with_context(|| format!("failed to read {}", transcript_path.display()))?;
    Ok(Some(CachedPlainTranscript { transcript }))
}

pub fn load_cached_transcript(
    app_paths: &AppPaths,
    cache_key: &str,
    force: bool,
) -> Result<Option<CachedTranscript>> {
    load_cache_entry(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        force,
        load_transcript,
    )
}

pub fn load_cached_plain_transcript(
    app_paths: &AppPaths,
    cache_key: &str,
    force: bool,
) -> Result<Option<CachedPlainTranscript>> {
    load_cache_entry(
        app_paths,
        &TRANSCRIPT_CACHE_SPEC,
        cache_key,
        force,
        load_plain_transcript,
    )
}

pub fn store_transcript(app_paths: &AppPaths, entry: TranscriptCacheEntry<'_>) -> Result<()> {
    let entry_dir = ensure_cache_entry_dir(app_paths, &TRANSCRIPT_CACHE_SPEC, entry.cache_key)?;
    let transcript_path = entry_dir.join("transcript.txt");
    let turns_path = entry_dir.join("turns.json");
    let words_path = entry_dir.join("words.json");
    write_text_file(&transcript_path, entry.transcript)?;
    write_json_file(&turns_path, &entry.turns)?;
    write_json_file(&words_path, &entry.words)?;
    write_manifest(
        &entry_dir.join(MANIFEST_FILE_NAME),
        &TranscriptManifest {
            created_at_ms: now_millis_u64()?,
            source_key: entry.source_key.to_owned(),
            display_name: entry.display_name.to_owned(),
            transcript_hash: hash_string(entry.transcript),
            transcript_file_name: "transcript.txt".to_owned(),
            turns_file_name: "turns.json".to_owned(),
            words_file_name: "words.json".to_owned(),
        },
    )?;
    Ok(())
}

pub fn store_plain_transcript(
    app_paths: &AppPaths,
    entry: PlainTranscriptCacheEntry<'_>,
) -> Result<()> {
    let entry_dir = ensure_cache_entry_dir(app_paths, &TRANSCRIPT_CACHE_SPEC, entry.cache_key)?;
    let transcript_path = entry_dir.join("transcript.txt");
    write_text_file(&transcript_path, entry.transcript)?;
    write_manifest(
        &entry_dir.join(MANIFEST_FILE_NAME),
        &PlainTranscriptManifest {
            created_at_ms: now_millis_u64()?,
            source_key: entry.source_key.to_owned(),
            display_name: entry.display_name.to_owned(),
            transcript_hash: hash_string(entry.transcript),
            transcript_file_name: "transcript.txt".to_owned(),
        },
    )?;
    Ok(())
}

pub fn transcript_cache_key(source_key: &str, transcription_mode: &str) -> String {
    format!("v2\n{source_key}\n{transcription_mode}")
}

pub fn plain_transcript_cache_key(source_key: &str, transcription_mode: &str) -> String {
    format!("v2\n{source_key}\n{transcription_mode}\nplain")
}

#[cfg(test)]
mod tests {
    use super::{
        PlainTranscriptCacheEntry, TranscriptCacheEntry, load_plain_transcript, load_transcript,
        plain_transcript_cache_key, store_plain_transcript, store_transcript, transcript_cache_key,
    };
    use crate::cache::{MANIFEST_FILE_NAME, cache_entry_dir};
    use crate::paths::AppPaths;
    use crate::speakers::SpeakerTurn;
    use crate::transcript::TranscriptWord;
    use color_eyre::Result;
    use serde_json::Value;
    use std::fs;

    fn test_paths(name: &str) -> AppPaths {
        AppPaths {
            cache_dir: std::env::temp_dir().join(name),
        }
    }

    #[test]
    fn transcript_cache_round_trip_preserves_manifest_shape() -> Result<()> {
        let app_paths = test_paths("smrze-cache-transcript-round-trip");
        let turns = vec![SpeakerTurn {
            start: 1.0,
            end: 2.0,
            speaker: "Speaker 1".to_owned(),
            text: "Hello".to_owned(),
        }];
        let words = vec![TranscriptWord {
            word: "hello".to_owned(),
            start_ms: 1000,
            end_ms: 1200,
        }];
        store_transcript(
            &app_paths,
            TranscriptCacheEntry {
                cache_key: "source-key\nvad",
                source_key: "source-key",
                display_name: "meeting",
                transcript: "[00:00:01.000-00:00:02.000] Speaker 1: Hello",
                turns: &turns,
                words: &words,
            },
        )?;

        let cached_transcript =
            load_transcript(&app_paths, "source-key\nvad")?.expect("transcript cache should load");
        assert_eq!(cached_transcript.display_name, "meeting");
        assert_eq!(cached_transcript.source_key, "source-key");
        assert_eq!(cached_transcript.turns, turns);
        assert_eq!(cached_transcript.words, words);

        let manifest_path = cache_entry_dir(
            &app_paths,
            &crate::cache::TRANSCRIPT_CACHE_SPEC,
            "source-key\nvad",
        )
        .join(MANIFEST_FILE_NAME);
        let manifest: Value = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
        assert_eq!(manifest["source_key"], "source-key");
        assert_eq!(manifest["display_name"], "meeting");
        assert_eq!(manifest["transcript_file_name"], "transcript.txt");
        assert_eq!(manifest["turns_file_name"], "turns.json");
        assert_eq!(manifest["words_file_name"], "words.json");
        assert!(manifest["transcript_hash"].as_str().is_some());

        let _ = fs::remove_dir_all(&app_paths.cache_dir);
        Ok(())
    }

    #[test]
    fn transcript_cache_key_varies_by_mode() {
        assert_ne!(
            transcript_cache_key("source-key", "fast"),
            transcript_cache_key("source-key", "vad")
        );
    }

    #[test]
    fn plain_transcript_cache_round_trip_preserves_manifest_shape() -> Result<()> {
        let app_paths = test_paths("smrze-cache-plain-transcript-round-trip");
        store_plain_transcript(
            &app_paths,
            PlainTranscriptCacheEntry {
                cache_key: "source-key\nvad\nplain",
                source_key: "source-key",
                display_name: "meeting",
                transcript: "Hello world",
            },
        )?;

        let cached_transcript = load_plain_transcript(&app_paths, "source-key\nvad\nplain")?
            .expect("plain transcript cache should load");
        assert_eq!(cached_transcript.transcript, "Hello world");

        let manifest_path = cache_entry_dir(
            &app_paths,
            &crate::cache::TRANSCRIPT_CACHE_SPEC,
            "source-key\nvad\nplain",
        )
        .join(MANIFEST_FILE_NAME);
        let manifest: Value = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
        assert_eq!(manifest["source_key"], "source-key");
        assert_eq!(manifest["display_name"], "meeting");
        assert_eq!(manifest["transcript_file_name"], "transcript.txt");
        assert!(manifest["transcript_hash"].as_str().is_some());
        assert!(manifest.get("turns_file_name").is_none());

        let _ = fs::remove_dir_all(&app_paths.cache_dir);
        Ok(())
    }

    #[test]
    fn plain_transcript_cache_key_varies_by_kind() {
        assert_ne!(
            plain_transcript_cache_key("source-key", "vad"),
            transcript_cache_key("source-key", "vad")
        );
    }
}
