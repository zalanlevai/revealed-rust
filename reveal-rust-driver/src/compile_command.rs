use std::path::Path;
use std::process::Command;

use rustc_data_structures::fx::FxHashSet;

use crate::config::CompilerInvocation;

/// Adjusted rustc command for the compilation of previously revealed code.
// TODO: Keep options in sync with `revealed_rust::compilation::configure_compiler`.
pub fn adjusted_compile_command(compiler_invocation: &CompilerInvocation, input_path: &Path, revealed_input_path: &Path, output_dir_path: &Path) -> Command {
    let mut cmd = Command::new(&compiler_invocation.rustc);

    // Enable the use of unstable and internal features emitted by rustc expansions, even on non-nightly toolchains.
    cmd.env("RUSTC_BOOTSTRAP", "1");

    let mut externs: FxHashSet<_> = Default::default();

    let mut rustc_args_iter = compiler_invocation.args.iter().peekable();
    while let Some(rustc_arg) = rustc_args_iter.next() {
        let mut opt_val = |name: &str, pop: bool| match rustc_arg {
            _ if *rustc_arg == name => match pop {
                true => rustc_args_iter.next().map(String::as_str),
                false => rustc_args_iter.peek().map(|s| s.as_str()),
            },
            _ if name.starts_with("--") => rustc_arg.strip_prefix(name)?.strip_prefix("="),
            _ => rustc_arg.strip_prefix(name),
        };

        macro peek_opt($name:expr) { opt_val($name, false) }
        macro pop_opt($name:expr) { opt_val($name, true) }

        // Replace original input path with the path of the revealed source.
        if Path::new(rustc_arg) == input_path {
            cmd.arg(revealed_input_path);
            continue;
        }

        // Remove output options set by Cargo, but only if this is a Cargo invocation.
        if compiler_invocation.cargo_invocation && (pop_opt!("--error-format").is_some() || pop_opt!("--json").is_some() || pop_opt!("--diagnostic-width").is_some()) {
            continue;
        }

        // Remove codegen and lint options that we replace later.
        if pop_opt!("--out-dir").is_some() || pop_opt!("--cap-lints").is_some() {
            continue;
        }

        // Remove Cargo's incremental compilation directory.
        if peek_opt!("-C").or_else(|| peek_opt!("--codegen")).is_some_and(|opt| opt.starts_with("incremental=")) {
            rustc_args_iter.next();
            continue;
        }

        if let Some(extern_spec) = pop_opt!("--extern") {
            let extern_name = match extern_spec.split_once('=') {
                Some((extern_name, _)) => extern_name,
                None => extern_spec,
            };
            externs.insert(extern_name);
            cmd.args(["--extern", extern_spec]);
            continue;
        }

        cmd.arg(rustc_arg);
    }

    cmd.arg("--out-dir").arg(output_dir_path);

    cmd.arg("--cap-lints=allow");

    // Externs for some std macros may have to be loaded.
    if !externs.contains("alloc") { cmd.arg("--extern=alloc"); }
    if !externs.contains("std_detect") { cmd.arg("--extern=std_detect"); }

    cmd
}
