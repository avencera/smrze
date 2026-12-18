use std::path::PathBuf;

use clap::{Parser, ValueEnum, builder::Styles};

pub fn get_styles() -> Styles {
    Styles::styled()
        .usage(
            anstyle::Style::new()
                .bold()
                .underline()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Yellow))),
        )
        .header(
            anstyle::Style::new()
                .bold()
                .underline()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Yellow))),
        )
        .literal(
            anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Green))),
        )
        .invalid(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Red))),
        )
        .error(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Red))),
        )
        .valid(
            anstyle::Style::new()
                .bold()
                .underline()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Green))),
        )
        .placeholder(
            anstyle::Style::new().fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::White))),
        )
}

/// Transcribe a media file or URL locally
#[derive(Debug, Parser)]
#[command(
    name = "smrze",
    author,
    version,
    long_version = env!("CARGO_PKG_VERSION"),
    about = "Transcribe speech and identify speakers locally",
    arg_required_else_help = true,
    styles = get_styles()
)]
pub struct Cli {
    /// Suppress non-error logs and downloader progress output
    #[arg(short, long)]
    pub quiet: bool,
    /// Recompute artifacts instead of reading from the artifact cache
    #[arg(long)]
    pub force: bool,
    /// Local media file or remote URL
    pub input: String,
    /// Write the result to this directory and print its path
    #[arg(short, long, value_name = "DIR")]
    pub output: Option<PathBuf>,
    /// Open the written transcript after it is created, requires --output
    #[arg(long, requires = "output")]
    pub open: bool,
    /// Transcription mode used by the ASR pipeline
    #[arg(short = 'm', long = "transcription-mode", value_enum)]
    pub transcription_mode: Option<TranscriptionMode>,
    /// Print only transcript text without timestamps or speaker diarization
    #[arg(long, conflicts_with_all = ["mode", "format"])]
    pub no_timestamps: bool,
    /// Transcript output mode
    #[arg(long, value_enum)]
    pub mode: Option<TranscriptMode>,
    /// Transcript output format
    #[arg(long, value_enum)]
    pub format: Option<TranscriptFormat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "kebab-case")]
pub enum TranscriptMode {
    #[value(alias = "turns")]
    Transcript,
    #[value(alias = "words")]
    Word,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "kebab-case")]
pub enum TranscriptFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "kebab-case")]
pub enum TranscriptionMode {
    Fast,
    Vad,
}

impl TranscriptionMode {
    pub const fn cache_key(self) -> &'static str {
        match self {
            Self::Fast => "fast",
            Self::Vad => "vad",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_media_and_options() {
        let cli = Cli::parse_from([
            "smrze",
            "input.wav",
            "-q",
            "--force",
            "-o",
            "out",
            "--open",
            "-m",
            "fast",
            "--mode",
            "words",
            "--format",
            "json",
        ]);
        assert_eq!(cli.input, "input.wav");
        assert!(cli.quiet && cli.force && cli.open);
        assert_eq!(cli.output, Some(PathBuf::from("out")));
        assert_eq!(cli.transcription_mode, Some(TranscriptionMode::Fast));
        assert_eq!(cli.mode, Some(TranscriptMode::Word));
        assert_eq!(cli.format, Some(TranscriptFormat::Json));
        assert_eq!(
            Cli::parse_from(["smrze", "input.wav", "--mode", "turns"]).mode,
            Some(TranscriptMode::Transcript)
        );
    }
    #[test]
    fn rejects_invalid_output_options() {
        assert!(Cli::parse_from(["smrze", "input.wav", "--no-timestamps"]).no_timestamps);
        for options in [["--mode", "word"], ["--format", "text"]] {
            assert!(
                Cli::try_parse_from([
                    "smrze",
                    "input.wav",
                    "--no-timestamps",
                    options[0],
                    options[1]
                ])
                .is_err()
            );
        }
        assert!(Cli::try_parse_from(["smrze", "input.wav", "--open"]).is_err());
        assert!(Cli::try_parse_from(["smrze", "transcript", "input.wav"]).is_err());
    }
}
