//! The application that a generator writes into, the flags that every `make:halogen-*` command takes,
//! and what a generator tells the user.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use laravel::console::{Console, clap};

/// What a generator did, or what it leaves to the user.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Note {
    Done(String),
    Warn(String),
    /// Code that the command couldn't add itself, for the user to paste.
    Snippet(String, String),
}

/// Prints a generator's notes, or its error, and returns its exit code.
pub(super) fn report(console: &mut Console, made: Result<Vec<Note>, String>) -> u8 {
    match made {
        Ok(notes) => {
            for note in notes {
                match note {
                    Note::Done(message) => console.success(message),
                    Note::Warn(message) => console.warn(message),
                    Note::Snippet(title, code) => console.note(title, code),
                }
            }
            0
        }
        Err(error) => {
            console.error(error);
            1
        }
    }
}

/// The flags that every `make:halogen-*` command takes, each meaning the same in all of them. A
/// command that writes no model's code refuses the model flags rather than ignoring them.
#[derive(Debug, Default, Clone, clap::Args)]
pub(crate) struct Flags {
    /// The model that the generated code is for, such as `Post`.
    #[arg(long, value_name = "MODEL")]
    pub(crate) model: Option<String>,
    /// The model's file, relative to the application, when the modules of `src/lib.rs` don't lead to it.
    #[arg(long, value_name = "FILE")]
    pub(crate) path: Option<PathBuf>,
    /// Fill the generated code in from the model's fields.
    #[arg(short = 'G', long)]
    pub(crate) generate: bool,
    /// Overwrite what the command writes, when it exists.
    #[arg(short = 'F', long)]
    pub(crate) force: bool,
}

impl Flags {
    /// `--generate` and `--force` as given, for a generator's tests.
    #[cfg(test)]
    pub(crate) fn with(generate: bool, force: bool) -> Self {
        Self {
            generate,
            force,
            ..Self::default()
        }
    }

    /// The model that `--model` or the command's own argument names, which must agree.
    pub(super) fn model_or(&self, argument: Option<&str>) -> Result<Option<String>, String> {
        match (argument, self.model.as_deref()) {
            (Some(argument), Some(model)) if argument != model => Err(format!(
                "The command names the model `{argument}` and --model names `{model}`: name it once."
            )),
            (argument, model) => Ok(argument.or(model).map(str::to_owned)),
        }
    }

    /// The model that `--model` or the command's own argument names, which the command needs.
    pub(super) fn model_required(&self, argument: Option<&str>) -> Result<String, String> {
        self.model_or(argument)?
            .ok_or_else(|| "Name the model, such as `Post`, or pass it with --model.".to_owned())
    }

    /// Fails for a command that reads no model, when the flags name or read one.
    pub(super) fn without_model(&self, command: &str) -> Result<(), String> {
        let given: Vec<&str> = [
            (self.model.is_some(), "--model"),
            (self.path.is_some(), "--path"),
            (self.generate, "--generate"),
        ]
        .into_iter()
        .filter_map(|(given, flag)| given.then_some(flag))
        .collect();
        match given.as_slice() {
            [] => Ok(()),
            flags => Err(format!(
                "`{command}` reads no model, so it takes no {}.",
                flags.join(" or ")
            )),
        }
    }
}

/// The application under `base`.
pub(super) struct Project<'a> {
    pub(super) base: &'a Path,
}

impl Project<'_> {
    pub(super) fn path(&self, file: &str) -> PathBuf {
        self.base.join(file)
    }

    pub(super) fn exists(&self, file: &str) -> bool {
        self.path(file).exists()
    }

    pub(super) fn read(&self, file: &str) -> Result<String, String> {
        fs::read_to_string(self.path(file)).map_err(|error| format!("Can't read {file}: {error}"))
    }

    /// Writes `contents` to `file`, a Rust file formatted with the application's rustfmt settings.
    pub(super) fn write(&self, file: &str, contents: &str) -> Result<(), String> {
        let path = self.path(file);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|error| format!("Can't create {}: {error}", dir.display()))?;
        }
        let contents = match file.ends_with(".rs") {
            true => rustfmt(self.base, contents),
            false => contents.to_owned(),
        };
        fs::write(&path, contents).map_err(|error| format!("Can't write {file}: {error}"))
    }

    /// Fails when `file` exists and the command may not overwrite it.
    pub(super) fn refuse_existing(&self, file: &str, force: bool) -> Result<(), String> {
        match self.exists(file) && !force {
            true => Err(format!("{file} already exists. Pass --force to overwrite it.")),
            false => Ok(()),
        }
    }
}

/// `source` formatted by rustfmt with the settings of the application at `base`, its `rustfmt.toml`,
/// or as it is when rustfmt isn't installed or can't parse it. An empty module stays empty.
pub(super) fn rustfmt(base: &Path, source: &str) -> String {
    if source.trim().is_empty() {
        return source.to_owned();
    }
    let child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .current_dir(base)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return source.to_owned();
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(source.as_bytes());
    }
    match child.wait_with_output() {
        Ok(output) if output.status.success() => String::from_utf8(output.stdout).unwrap_or_else(|_| source.to_owned()),
        _ => source.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_flags_agree_with_the_commands_argument() {
        let flags = Flags {
            model: Some("Post".into()),
            ..Flags::default()
        };
        assert_eq!(flags.model_or(None), Ok(Some("Post".into())));
        assert_eq!(flags.model_required(Some("Post")), Ok("Post".into()));
        assert!(flags.model_or(Some("Tag")).is_err());
        assert!(Flags::default().model_required(None).is_err());
        assert_eq!(
            flags.without_model("make:halogen-page"),
            Err("`make:halogen-page` reads no model, so it takes no --model.".into())
        );
        assert_eq!(Flags::default().without_model("make:halogen-page"), Ok(()));
    }

    #[test]
    fn rust_is_formatted_with_the_applications_settings() {
        let base = std::env::temp_dir().join(format!("halogen-rustfmt-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let source = "fn main() { let total = [1, 2, 3].iter().map(|n| n * 2).filter(|n| *n > 2).sum::<i32>(); }\n";
        assert_eq!(
            rustfmt(&base, source),
            "fn main() {\n    let total = [1, 2, 3]\n        .iter()\n        .map(|n| n * 2)\n        .filter(|n| *n > 2)\n        \
             .sum::<i32>();\n}\n"
        );
        fs::write(base.join("rustfmt.toml"), "max_width = 120\nchain_width = 100\n").unwrap();
        assert_eq!(
            rustfmt(&base, source),
            "fn main() {\n    let total = [1, 2, 3].iter().map(|n| n * 2).filter(|n| *n > 2).sum::<i32>();\n}\n"
        );
        assert_eq!(rustfmt(&base, "fn broken( {"), "fn broken( {");
        let _ = fs::remove_dir_all(&base);
    }
}
