# Changelog

## [Unreleased]

## [0.2.0] - 2026-12-18

### Added

- Install smrze from crates.io or npm.
- Run transcription with CUDA on Linux and Windows x86_64 or Core ML on Apple Silicon Macs.

### Changed

- Run `smrze <input>` directly. Omit the old `transcript` subcommand.
- Transcription and speaker labels now use dialogrs with scriptrs 0.5 and speakrs 0.8.

### Removed

- Removed the `summarize` subcommand and the Swift, Apple Foundation Models and MLX dependencies.

## [0.1.1] - 2026-06-04

### Fixed

- Fixed audio decoding on macOS.

## [0.1.0] - 2026-06-04

### Added

- Transcribe recordings and generate local summaries on macOS.
