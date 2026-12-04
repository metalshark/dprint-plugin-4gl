//! Helpers for the codegen tasks: a working-directory stack, process running and the rustfmt step that
//! turns a token stream into a generated file.
//!
//! Vendored from Biome (`xtask/glue`), cut to what the grammar and formatter generators use and folded into
//! this crate. See `THIRD_PARTY_NOTICES.md` for the Biome commit.

use std::{
    cell::RefCell,
    env,
    fmt::Display,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::OnceLock,
};

pub use anyhow::Result;
use anyhow::{Context, anyhow, bail};

pub(crate) mod fs2 {
    use std::{fs, path::Path};

    use anyhow::{Context, Result};

    pub(crate) fn read_to_string<P: AsRef<Path>>(path: P) -> Result<String> {
        let path = path.as_ref();
        fs::read_to_string(path).with_context(|| format!("Failed to read {}", path.display()))
    }

    pub(crate) fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> Result<()> {
        let path = path.as_ref();
        fs::write(path, contents).with_context(|| format!("Failed to write {}", path.display()))
    }

    pub(crate) fn create_dir_all<P: AsRef<Path>>(path: P) -> Result<()> {
        let path = path.as_ref();
        fs::create_dir_all(path).with_context(|| format!("Failed to create dir {}", path.display()))
    }
}

macro_rules! run {
    ($($expr:expr),*) => {
        run!($($expr),*; echo = true)
    };
    ($($expr:expr),* ; echo = $echo:expr) => {
        run_process(format!($($expr),*), $echo, None)
    };
    ($($expr:expr),* ;  <$stdin:expr) => {
        run_process(format!($($expr),*), false, Some($stdin))
    };
}

pub struct Pushd {
    _p: (),
}

/// Changes the working directory to `path` until the returned guard is dropped.
pub fn pushd(path: impl Into<PathBuf>) -> Pushd {
    Env::with(|env| env.pushd(path.into()));
    Pushd { _p: () }
}

impl Drop for Pushd {
    fn drop(&mut self) {
        Env::with(|env| env.popd())
    }
}

/// The repository root, two levels above this crate.
pub fn project_root() -> PathBuf {
    Path::new(
        &env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned()),
    )
    .ancestors()
    .nth(2)
    .unwrap()
    .to_path_buf()
}

pub fn reformat(text: impl Display) -> Result<String> {
    reformat_without_preamble(text).map(prepend_generated_preamble)
}

pub fn reformat_with_command(text: impl Display, command: impl Display) -> Result<String> {
    reformat_without_preamble(text).map(|formatted| {
        format!("//! {GENERATED_BY} Run '{command}' to re-generate the file.\n\n{formatted}")
    })
}

pub const PREAMBLE: &str = "Generated file, do not edit by hand, see `xtask/codegen`";

/// The start of the header `reformat_with_command` writes; a file that carries it was written by the
/// formatter generator and may be rewritten or deleted by it.
pub const GENERATED_BY: &str = "This is a generated file. Don't modify it by hand!";

pub fn prepend_generated_preamble(content: impl Display) -> String {
    let content = content.to_string();
    assert!(
        !content.contains(PREAMBLE),
        "content already contains the generated preamble — was reformat() called twice?"
    );
    format!("//! {PREAMBLE}\n\n{content}")
}

pub fn reformat_without_preamble(text: impl Display) -> Result<String> {
    ensure_rustfmt()?;
    let output = run!(
        "rustfmt";
        <text.to_string().as_bytes()
    )?;

    Ok(format!("{output}\n"))
}

static IS_RUSTFMT_CHECKED: OnceLock<()> = OnceLock::new();

pub fn ensure_rustfmt() -> Result<()> {
    if IS_RUSTFMT_CHECKED.get().is_some() {
        return Ok(());
    }

    let out = run!("rustfmt --version")?;
    if !out.contains("stable") {
        bail!(
            "Failed to run rustfmt from toolchain 'stable'. \
             Please run `rustup component add rustfmt --toolchain stable` to install it.",
        )
    }

    // e.g. "rustfmt 1.8.0-stable (4d91de4e48 2025-02-17)"
    let (_, version) = out
        .split_once(' ')
        .ok_or_else(|| anyhow!("unexpected `rustfmt --version` output: `{out}`"))?;
    let mut version = version
        .split('.')
        .filter_map(|s| str::parse::<usize>(s).ok());
    let major = version.next();
    let minor = version.next();
    if major != Some(1) || minor.is_none_or(|minor| minor < 8) {
        // `--style_edition=2024` requires 1.8.0 or later.
        bail!(
            "The installed rustfmt is outdated, 1.8.0 or later is required. \
             Please run `rustup update stable` to update it.",
        )
    }

    IS_RUSTFMT_CHECKED.get_or_init(|| ());

    Ok(())
}

fn run_process(cmd: String, echo: bool, stdin: Option<&[u8]>) -> Result<String> {
    run_process_inner(&cmd, echo, stdin).with_context(|| format!("process `{cmd}` failed"))
}

fn run_process_inner(cmd: &str, echo: bool, stdin: Option<&[u8]>) -> Result<String> {
    let mut args = shelx(cmd);
    let binary = args.remove(0);
    let current_dir = Env::with(|it| it.cwd().to_path_buf());

    if echo {
        println!("> {cmd}")
    }

    let mut command = Command::new(binary);
    command
        .args(args)
        .current_dir(current_dir)
        .stderr(Stdio::inherit());
    let output = match stdin {
        None => command.stdin(Stdio::null()).output(),
        Some(stdin) => {
            command.stdin(Stdio::piped()).stdout(Stdio::piped());
            let mut process = command.spawn()?;
            process.stdin.take().unwrap().write_all(stdin)?;
            process.wait_with_output()
        }
    }?;
    let stdout = String::from_utf8(output.stdout)?;

    if echo {
        print!("{stdout}")
    }

    if !output.status.success() {
        bail!("{}", output.status)
    }

    Ok(stdout.trim().to_string())
}

fn shelx(cmd: &str) -> Vec<String> {
    let mut res = Vec::new();
    for (string_piece, in_quotes) in cmd.split('\'').zip([false, true].iter().copied().cycle()) {
        if in_quotes {
            res.push(string_piece.to_string())
        } else if !string_piece.is_empty() {
            res.extend(
                string_piece
                    .split_ascii_whitespace()
                    .map(|it| it.to_string()),
            )
        }
    }
    res
}

struct Env {
    pushd_stack: Vec<PathBuf>,
}

impl Env {
    fn with<F: FnOnce(&mut Self) -> T, T>(f: F) -> T {
        thread_local! {
            static ENV: RefCell<Env> = RefCell::new(Env {
                pushd_stack: vec![env::current_dir().unwrap()],
            });
        }
        ENV.with(|it| f(&mut it.borrow_mut()))
    }

    fn pushd(&mut self, dir: PathBuf) {
        let dir = self.cwd().join(dir);
        self.pushd_stack.push(dir);
        env::set_current_dir(self.cwd()).unwrap();
    }
    fn popd(&mut self) {
        self.pushd_stack.pop().unwrap();
        env::set_current_dir(self.cwd()).unwrap();
    }
    fn cwd(&self) -> &Path {
        self.pushd_stack.last().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepend_generated_preamble_adds_preamble() {
        let result = prepend_generated_preamble("fn main() {}");
        assert!(result.starts_with("//!"));
        assert_eq!(result.matches(PREAMBLE).count(), 1);
    }

    #[test]
    #[should_panic(expected = "content already contains the generated preamble")]
    fn prepend_generated_preamble_rejects_duplicate() {
        let once = prepend_generated_preamble("fn main() {}");
        prepend_generated_preamble(once);
    }
}
