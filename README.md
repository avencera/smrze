# smrze

Transcribe audio and video on your computer. [dialogrs](https://crates.io/crates/dialogrs) identifies speakers and gives each turn a time range. The first run downloads the models. Speech processing stays on your computer.

## Requirements

- macOS on Apple Silicon uses Core ML.
- Linux and Windows on x86_64 use NVIDIA CUDA. Install a compatible NVIDIA driver, cuBLAS and cuDNN.
- Install `ffmpeg` for media conversion. For URLs, also install `yt-dlp`. Make sure the commands are on your PATH.

## Install

Use Cargo with stable Rust, or install the command with npm.

```sh
cargo install smrze
```

```sh
npm install -g smrze
```

You can also run `npx smrze ./meeting.mp4` or download the archive for your system from [GitHub Releases](https://github.com/avencera/smrze/releases). Extract the executable to a directory on your PATH.

## Use

```sh
smrze ./meeting.mp4
smrze "https://example.org/interview.mp4" --output ./out
smrze ./meeting.mp4 --no-timestamps
smrze ./meeting.mp4 --mode word --format json
smrze ./meeting.mp4 -m fast --force --quiet
smrze ./meeting.mp4 -m vad -o ./out --open
```

By default, smrze prints each speaker turn with its start and end times. Use `-o DIR` or `--output DIR` to save the result and print its path. Add `--open` to open the file.

| Mode | Text file | JSON file |
| --- | --- | --- |
| `--mode transcript` or `turns` | `transcript.txt` (default) | `turns.json` |
| `--mode word` or `words` | `words.txt` | `words.json` (default) |

In version 0.2, word output keeps punctuation. For example, `Ready?` includes the question mark. Word times can overlap.

Use `--format text` or `--format json` to select a format. JSON times are in milliseconds. Use `--no-timestamps` alone without `--mode` or `--format` for plain text. This skips speaker identification and can reuse a cached transcript.

- `-m vad` (default) uses voice activity detection. Use `-m fast` to skip it. The long option is `--transcription-mode`.
- `--force` processes the input again and bypasses cached audio and transcripts.
- `-q` or `--quiet` hides progress messages and warnings.

## License

[Apache 2.0](LICENSE)
