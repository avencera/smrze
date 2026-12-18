use crate::speakers::SpeakerTurn;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptTurnJson {
    pub start_ms: u64,
    pub end_ms: u64,
    pub speaker: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptWord {
    pub word: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

pub fn render_transcript(turns: &[SpeakerTurn]) -> String {
    if turns.is_empty() {
        return String::new();
    }

    let mut lines = Vec::with_capacity(turns.len());
    for turn in turns {
        if turn.text.is_empty() {
            continue;
        }
        lines.push(format!(
            "[{}-{}] {}: {}",
            format_timestamp(turn.start),
            format_timestamp(turn.end),
            turn.speaker,
            turn.text
        ));
    }
    lines.join("\n")
}

pub fn transcript_turns_json(turns: &[SpeakerTurn]) -> Vec<TranscriptTurnJson> {
    turns
        .iter()
        .filter(|turn| !turn.text.is_empty())
        .map(|turn| {
            let (start_ms, end_ms) = normalized_time_range(turn.start, turn.end);
            TranscriptTurnJson {
                start_ms,
                end_ms,
                speaker: turn.speaker.clone(),
                text: turn.text.clone(),
            }
        })
        .collect()
}

pub fn render_word_lines(words: &[TranscriptWord]) -> String {
    words
        .iter()
        .map(|word| {
            format!(
                "[{}-{}] {}",
                format_timestamp(word.start_ms as f64 / 1000.0),
                format_timestamp(word.end_ms as f64 / 1000.0),
                word.word
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_timestamp(seconds: f64) -> String {
    let total_millis = seconds_to_millis(seconds);
    let hours = total_millis / 3_600_000;
    let minutes = (total_millis % 3_600_000) / 60_000;
    let secs = (total_millis % 60_000) / 1000;
    let millis = total_millis % 1000;
    format!("{hours:02}:{minutes:02}:{secs:02}.{millis:03}")
}

fn seconds_to_millis(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds >= 0.0 {
        (seconds * 1000.0).round() as u64
    } else {
        0
    }
}

fn normalized_time_range(start: f64, end: f64) -> (u64, u64) {
    let start_ms = seconds_to_millis(start);

    let mut end_ms = seconds_to_millis(end);
    if end_ms < start_ms {
        end_ms = start_ms;
    }
    (start_ms, end_ms)
}

pub fn from_dialog(turns: Vec<dialogrs::Turn>) -> (Vec<SpeakerTurn>, Vec<TranscriptWord>) {
    use std::collections::HashMap;
    let mut labels = HashMap::new();
    let mut words = Vec::new();
    let turns = turns
        .into_iter()
        .map(|turn| {
            let text = turn.text();
            let next = labels.len() + 1;
            let number = turn
                .speaker
                .map_or(1, |label| *labels.entry(label).or_insert(next));
            words.extend(turn.words.into_iter().map(|word| {
                let (start_ms, end_ms) = normalized_time_range(word.start, word.end);
                TranscriptWord {
                    word: word.text,
                    start_ms,
                    end_ms,
                }
            }));
            SpeakerTurn {
                start: turn.start,
                end: turn.end,
                speaker: format!("Speaker {number}"),
                text,
            }
        })
        .collect();
    (turns, words)
}
