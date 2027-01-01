//! The application that a generator writes into, the flags that every `make:halogen-*` command takes,
//! and what a generator tells the user.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use laravel::console::{Console, clap};
use laravel::str::Str;

use super::edit;
use super::model::{Crate, Declared};
use super::stub::use_path;

/// The admin panel's file, whose modules hold what the generators write.
pub(super) const PANEL: &str = "src/admin/mod.rs";
const LIB: &str = "src/lib.rs";
const APP: &str = "src/app.rs";

/// The module of the panel that a generator writes into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PanelModule {
    /// The panel's ID type, such as `Write`, unless it is the admin panel.
    pub(super) id: Option<String>,
    pub(super) name: String,
}

impl PanelModule {
    /// The module of the panel whose ID type is `panel`, or else of the admin panel.
    pub(crate) fn of(panel: Option<&str>) -> Self {
        let id = panel.map(Str::studly).filter(|panel| panel != "Admin");
        let name = id.as_deref().map_or_else(|| "admin".to_owned(), Str::snake);
        Self { id, name }
    }

    /// The file or directory at `path` under the module, such as `src/write/widgets/mod.rs`.
    pub(super) fn file(&self, path: &str) -> String {
        format!("src/{}/{path}", self.name)
    }

    /// Whether the panel has a resource of `model`, whose query scope and policy a relationship select, its filter and a
    /// relation manager follow: one that its module declares, or that the command writes, as it does for each of
    /// `adding`. The panel doesn't boot with one of another model.
    pub(super) fn has_resource(&self, krate: &Crate, adding: &[String], model: &str) -> bool {
        adding.iter().any(|added| added == model) || krate.resource_under(&self.file(""), model).is_some()
    }

    /// The panel's resource of `model`, or the one that `--resource` names, where the model has several.
    pub(super) fn resource_of<'a>(
        &self,
        krate: &'a Crate,
        model: &str,
        named: Option<&str>,
    ) -> Result<(&'a str, &'a Declared), String> {
        if let Some(named) = named {
            let named = match named.studly() {
                studly if studly.ends_with("Resource") => studly,
                studly => format!("{studly}Resource"),
            };
            return match krate.resource(&named) {
                Some((_, declared)) if declared.argument("model") != Some(model) => Err(format!(
                    "{named} is the resource of `{}`, not `{model}`.",
                    declared.argument("model").unwrap_or_default()
                )),
                Some(resource) => Ok(resource),
                None => Err(format!(
                    "There's no `#[halogen::resource] impl {named}` in the modules of src/lib.rs."
                )),
            };
        }
        let found: Vec<_> = krate.resources_under(&self.file(""), model).collect();
        match found.as_slice() {
            [resource] => Ok(*resource),
            [] => Err(format!(
                "The panel has no resource of `{model}`: create it first, with `{} {model}`, or name another panel's with \
                 --resource.",
                self.command("halogen-resource")
            )),
            several => {
                let names: Vec<&str> = several.iter().map(|(name, _)| *name).collect();
                Err(format!(
                    "`{model}` has several resources: name one with --resource, {}.",
                    names.join(" or ")
                ))
            }
        }
    }

    /// The generator `make:{command}` for this panel, to print.
    pub(super) fn command(&self, command: &str) -> String {
        match &self.id {
            None => format!("laravel make:{command}"),
            Some(id) => format!("laravel make:{command} --panel {id}"),
        }
    }

    /// The path of its `module` in the crate, such as `crate::write::widgets`.
    pub(super) fn path(&self, module: &str) -> String {
        format!("crate::{}::{module}", self.name)
    }
}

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

/// The flags that the `make:halogen-*` commands take, each meaning the same in all of them.
/// `make:halogen-widget` alone repeats `--model`, so it declares its own. A command that writes no
/// model's code refuses the model flags rather than ignoring them.
#[derive(Debug, Default, Clone, clap::Args)]
pub(crate) struct Flags {
    /// The model that the generated code is for, such as `Post`.
    #[arg(long, value_name = "MODEL")]
    pub(crate) model: Option<String>,
    /// The model's file, relative to the application, when the modules of `src/lib.rs` don't lead to it.
    #[arg(long, value_name = "FILE")]
    pub(crate) path: Option<PathBuf>,
    /// Overwrite what the command writes, when it exists.
    #[arg(short = 'F', long)]
    pub(crate) force: bool,
}

impl Flags {
    /// `--force` alone, for a generator's tests.
    #[cfg(test)]
    pub(crate) fn forced() -> Self {
        Self {
            force: true,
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
        let given: Vec<&str> = [(self.model.is_some(), "--model"), (self.path.is_some(), "--path")]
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

/// What became of an edit of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Edit {
    Written,
    /// The file has the change already.
    Unchanged,
    /// There's no such file, or no place in it for the change, which is left to the user.
    Unplaced,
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
        let contents = if file.ends_with(".rs") {
            rustfmt(self.base, contents)
        } else {
            contents.to_owned()
        };
        fs::write(&path, contents).map_err(|error| format!("Can't write {file}: {error}"))
    }

    /// Fails when `file` exists and the command may not overwrite it.
    pub(super) fn refuse_existing(&self, file: &str, force: bool) -> Result<(), String> {
        if self.exists(file) && !force {
            return Err(format!("{file} already exists. Pass --force to overwrite it."));
        }
        Ok(())
    }

    /// Writes `file` as `edit` changes it.
    pub(super) fn edit(&self, file: &str, edit: impl FnOnce(&str) -> Option<String>) -> Result<Edit, String> {
        if !self.exists(file) {
            return Ok(Edit::Unplaced);
        }
        let source = self.read(file)?;
        Ok(match edit(&source) {
            Some(edited) if edited == source => Edit::Unchanged,
            Some(edited) => {
                self.write(file, &edited)?;
                Edit::Written
            }
            None => Edit::Unplaced,
        })
    }

    /// Exports `items` of the module `module` from its parent's `file`, which it creates when there is
    /// none, and returns what became of it.
    pub(super) fn export(
        &self,
        file: &str,
        module: &str,
        items: &[&str],
        notes: &mut Vec<Note>,
    ) -> Result<Edit, String> {
        if !self.exists(file) {
            self.write(file, "")?;
        }
        let exported = self.edit(file, |source| edit::add_module(source, module, items))?;
        if exported == Edit::Unplaced {
            notes.push(Note::Snippet(
                format!("Export {} from {file}", items.join(" and ")),
                format!("mod {module};\n\npub use {};", use_path(module, items)),
            ));
        }
        Ok(exported)
    }

    /// Declares `pub mod module;` in `file`, and returns what became of it.
    pub(super) fn declare(&self, file: &str, module: &str, notes: &mut Vec<Note>) -> Result<Edit, String> {
        self.declare_module(file, module, true, notes)
    }

    fn declare_module(&self, file: &str, module: &str, public: bool, notes: &mut Vec<Note>) -> Result<Edit, String> {
        let declared = self.edit(file, |source| edit::declare_module(source, module, public))?;
        if declared == Edit::Unplaced {
            let visibility = if public { "pub " } else { "" };
            notes.push(Note::Snippet(
                format!("Declare the module in {file}"),
                format!("{visibility}mod {module};"),
            ));
        }
        Ok(declared)
    }

    /// The file of `panel`'s test `module`, in the directory that Cargo builds as one test program,
    /// `tests/admin/`, or `tests/admin_panel/` beside a `tests/admin.rs`, since Cargo refuses two
    /// programs of one name.
    pub(super) fn test_file(&self, panel: &PanelModule, module: &str) -> String {
        let name = &panel.name;
        let suffix = if self.exists(&format!("tests/{name}.rs")) {
            "_panel"
        } else {
            ""
        };
        format!("tests/{name}{suffix}/{module}.rs")
    }

    /// Declares the test `file` in the `main.rs` beside it, which it creates when there is none.
    pub(super) fn declare_test(&self, file: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        let (directory, test) = file.rsplit_once('/').unwrap_or(("tests", file));
        let main = format!("{directory}/main.rs");
        if !self.exists(&main) {
            self.write(&main, "")?;
        }
        self.declare_module(&main, test.trim_end_matches(".rs"), false, notes)?;
        Ok(())
    }

    /// Declares `pub mod module;` in `src/lib.rs`.
    pub(super) fn declare_in_lib(&self, module: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        if self.declare(LIB, module, notes)? == Edit::Written {
            notes.push(Note::Done(format!("Declared the `{module}` module in {LIB}.")));
        }
        Ok(())
    }

    /// Declares `pub mod module;` in the file of `panel`, and adds `name`, a `kind` such as a page, to
    /// the panel with `call`.
    pub(super) fn add_to_panel(
        &self,
        panel: &str,
        module: &str,
        kind: &str,
        name: &str,
        call: &str,
        notes: &mut Vec<Note>,
    ) -> Result<(), String> {
        if !self.exists(panel) {
            let command = if panel == PANEL {
                "halogen:install"
            } else {
                "make:halogen-panel"
            };
            notes.push(Note::Warn(format!(
                "There's no {panel}: run `{command}` to create the panel."
            )));
            notes.push(Note::Snippet(
                format!("Then declare the module in {panel} and add the {kind} to the panel"),
                format!("pub mod {module};\n\n{call}"),
            ));
            return Ok(());
        }
        self.declare(panel, module, notes)?;
        match self.edit(panel, |source| edit::add_to_panel(source, call))? {
            Edit::Written => notes.push(Note::Done(format!("Added {name} to the panel in {panel}."))),
            Edit::Unchanged => {}
            Edit::Unplaced => notes.push(Note::Snippet(
                format!("Add the {kind} to the panel in {panel}"),
                call.to_owned(),
            )),
        }
        Ok(())
    }

    /// Adds the panel of the module `module` to the application's providers in `src/app.rs`.
    pub(super) fn register_panel(&self, module: &str, notes: &mut Vec<Note>) -> Result<(), String> {
        match self.edit(APP, |source| edit::add_provider(source, module))? {
            Edit::Written => notes.push(Note::Done(format!("Registered the panel in {APP}."))),
            Edit::Unchanged => {}
            Edit::Unplaced => notes.push(Note::Snippet(
                format!("Register the panel in {APP}: import `crate::{module}` and add it to the providers"),
                format!(
                    "use crate::{module};\n\n.with_providers(|providers| {{\n    providers.add({module}::panel());\n}})"
                ),
            )),
        }
        Ok(())
    }

    /// Warns of each of `models` that has no factory, with which the test in `file` creates its records.
    pub(super) fn check_factories(&self, krate: &Crate, file: &str, models: BTreeSet<&str>, notes: &mut Vec<Note>) {
        for model in models {
            if krate.find(&format!("{model}Factory")).is_none() {
                notes.push(Note::Warn(format!(
                    "{file} creates its {model} records with `{model}::factory()`: give {model} a factory before you \
                     run it."
                )));
            }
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
