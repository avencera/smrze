use color_eyre::{
    Result,
    eyre::{Context, eyre},
};
use std::fs;
use std::path::{Path, PathBuf};

use crate::utils::expand_path;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub cache_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct RunPaths {
    pub scratch_dir: PathBuf,
    pub final_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        let cache_dir = base_dir()?.join("smrze");
        fs::create_dir_all(&cache_dir)
            .with_context(|| format!("failed to create {}", cache_dir.display()))?;

        Ok(Self { cache_dir })
    }

    pub fn scriptrs_model_cache(&self) -> PathBuf {
        self.cache_dir.join("models").join("scriptrs")
    }

    pub fn speakrs_model_cache(&self) -> PathBuf {
        self.cache_dir.join("models").join("speakrs")
    }
}
impl RunPaths {
    pub fn create(output_dir: &Path) -> Result<Self> {
        let final_dir = expand_path(output_dir)?;
        fs::create_dir_all(&final_dir)
            .with_context(|| format!("failed to create {}", final_dir.display()))?;
        // keep the rename on the output filesystem even when the cache is on another drive
        let scratch_dir = final_dir.join(format!(
            ".smrze-{}-{}",
            std::process::id(),
            crate::utils::now_millis()?
        ));
        fs::create_dir(&scratch_dir)
            .with_context(|| format!("failed to create {}", scratch_dir.display()))?;
        Ok(RunPaths {
            scratch_dir,
            final_dir,
        })
    }
}

fn base_dir() -> Result<PathBuf> {
    use std::env::var_os;
    let base = var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    #[cfg(windows)]
    let base = base
        .or_else(|| var_os("LOCALAPPDATA").map(PathBuf::from))
        .or_else(|| var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".cache")));
    base.ok_or_else(|| eyre!("cannot find a cache directory, set XDG_CACHE_HOME"))
}

#[cfg(test)]
mod tests {
    use super::RunPaths;
    use crate::output::{commit_output, stage_named_output};
    use color_eyre::Result;
    use std::fs;
    #[test]
    fn create_run_uses_explicit_output_dir() -> Result<()> {
        let root = std::env::temp_dir().join("smrze-test-explicit-output");
        let _ = fs::remove_dir_all(&root);

        let output_dir = root.join("custom-output");
        let run_paths = RunPaths::create(&output_dir)?;

        assert_eq!(run_paths.final_dir, output_dir);
        assert_eq!(run_paths.scratch_dir.parent(), Some(output_dir.as_path()));
        let staged = stage_named_output(&run_paths.scratch_dir, "words.txt", "Hello!")?;
        let dest = output_dir.join("words.txt");
        commit_output(&staged, &dest)?;
        assert_eq!(fs::read_to_string(dest)?, "Hello!\n");
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }
}
