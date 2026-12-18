use crate::{cli::TranscriptionMode, paths::AppPaths};
use color_eyre::Result;
#[cfg(any(
    target_os = "macos",
    all(
        any(target_os = "linux", target_os = "windows"),
        target_arch = "x86_64"
    )
))]
use scriptrs::ParakeetDeployment;
use scriptrs::{
    LongFormConfig, LongFormMode, LongFormTranscriptionPipeline, ModelBundle,
    ModelManager as ScriptModelManager,
};
use speakrs::{ExecutionMode, ModelManager as SpeakerModelManager, OwnedDiarizationPipeline};

#[cfg(target_os = "macos")]
fn deployment(manager: ScriptModelManager, vad: bool) -> Result<ModelBundle> {
    Ok(manager.ensure_with_deployment(ParakeetDeployment::v3(), vad)?)
}
#[cfg(all(
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
fn deployment(manager: ScriptModelManager, vad: bool) -> Result<ModelBundle> {
    Ok(manager.ensure_native(ParakeetDeployment::v3(), vad)?)
}
fn execution_mode() -> Result<ExecutionMode> {
    #[cfg(target_os = "macos")]
    {
        Ok(ExecutionMode::CoreMlFast)
    }
    #[cfg(all(
        any(target_os = "linux", target_os = "windows"),
        target_arch = "x86_64"
    ))]
    {
        Ok(ExecutionMode::Cuda)
    }
    #[cfg(not(any(
        target_os = "macos",
        all(
            any(target_os = "linux", target_os = "windows"),
            target_arch = "x86_64"
        )
    )))]
    {
        Err(color_eyre::eyre::eyre!(
            "smrze supports macOS (Core ML) and Linux or Windows x86_64 (CUDA)"
        ))
    }
}
#[cfg(not(any(
    target_os = "macos",
    all(
        any(target_os = "linux", target_os = "windows"),
        target_arch = "x86_64"
    )
)))]
fn deployment(_: ScriptModelManager, _: bool) -> Result<ModelBundle> {
    Err(color_eyre::eyre::eyre!(
        "smrze supports macOS (Core ML) and Linux or Windows x86_64 (CUDA)"
    ))
}
pub fn transcriber(
    paths: &AppPaths,
    mode: TranscriptionMode,
) -> Result<(LongFormTranscriptionPipeline, LongFormConfig)> {
    let manager = ScriptModelManager::with_cache_dir(paths.scriptrs_model_cache())?;
    let bundle = deployment(manager, mode == TranscriptionMode::Vad)?;
    let mut config = LongFormConfig::for_bundle(&bundle);
    config.mode = match mode {
        TranscriptionMode::Fast => LongFormMode::Fast,
        TranscriptionMode::Vad => LongFormMode::Vad,
    };
    Ok((LongFormTranscriptionPipeline::from_bundle(bundle)?, config))
}
pub fn diarizer(paths: &AppPaths) -> Result<OwnedDiarizationPipeline> {
    let mode = execution_mode()?;
    let dir = SpeakerModelManager::with_cache_dir(paths.speakrs_model_cache())?.ensure(mode)?;
    Ok(OwnedDiarizationPipeline::from_dir(dir, mode)?)
}
