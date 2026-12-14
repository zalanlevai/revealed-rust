use std::path::PathBuf;

use rustc_interface::Config as CompilerConfig;

pub struct CompilerInvocation {
    pub rustc: PathBuf,
    pub args: Vec<String>,
    pub cargo_invocation: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UnstableFlags {
    pub verify_ast_lowering: bool,
}

pub struct Options {
    pub verbosity: u8,
    pub report_timings: bool,

    pub unstable_flags: UnstableFlags,
}

pub struct Config {
    pub compiler_config: CompilerConfig,
    pub compiler_invocation: CompilerInvocation,
    pub invocation_fingerprint: Option<String>,
    pub reveal_rust_target_dir_root: Option<PathBuf>,
    pub output_dir_path: Option<PathBuf>,
    pub opts: Options,
}

impl Config {
    pub fn target_dir_root(&self) -> PathBuf {
        self.reveal_rust_target_dir_root.clone().unwrap_or(self.compiler_config.output_dir.clone().unwrap_or_default())
    }
}
