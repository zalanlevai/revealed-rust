use std::collections::BTreeMap;

use rustc_feature::UnstableFeatures;
use rustc_interface::Config as CompilerConfig;
use rustc_lint_defs::Level as LintLevel;
use rustc_session::config::{ExternEntry, ExternLocation, Externs};

/// Configure the compiler for the compilation of previously revealed code.
// TODO: Keep options in sync with `reveal_rust_driver::compile_command::adjusted_build_command`.
pub fn configure_compiler(compiler_config: &mut CompilerConfig) {
    // The generated crate code uses many unstable and internal features, most of which are emitted by rustc itself.
    compiler_config.opts.unstable_features = UnstableFeatures::Allow;
    // Disable lints on generated crate code.
    compiler_config.opts.lint_cap = Some(LintLevel::Allow);

    let mut externs = BTreeMap::<String, ExternEntry>::new();
    for (key, entry) in compiler_config.opts.externs.iter() {
        externs.insert(key.clone(), entry.clone());
    }
    // Externs for some std macros may have to be loaded.
    externs.insert("alloc".to_owned(), ExternEntry {
        location: ExternLocation::FoundInLibrarySearchDirectories,
        is_private_dep: false,
        add_prelude: true,
        nounused_dep: false,
        force: false,
    });
    externs.insert("std_detect".to_owned(), ExternEntry {
        location: ExternLocation::FoundInLibrarySearchDirectories,
        is_private_dep: false,
        add_prelude: true,
        nounused_dep: false,
        force: false,
    });
    compiler_config.opts.externs = Externs::new(externs);
}
