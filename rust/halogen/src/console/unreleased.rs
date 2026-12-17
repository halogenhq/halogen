use std::path::Path;

use serde::Deserialize;

use super::project::Note;

/// What a generated crate's manifest names of Halogen beyond its requirement: on a commit between two releases, the
/// renderer that its tests run on, which `cargo add` can't take from crates.io, and the patch that builds both from
/// Halogen's repository.
#[derive(Debug)]
pub(super) struct Unreleased {
    version: &'static str,
    /// A dev-dependency's line, or nothing.
    pub(super) renderer: String,
    /// The manifest's `[patch.crates-io]` section, or nothing.
    pub(super) patch: String,
}

impl Unreleased {
    /// Of the application at `base`, whose panel's renderer is the crate `renderer`, such as `halogen_react`, on this
    /// Halogen: `0.5.0` for a release, or `0.5.0-dev.0` for a commit of its `main` branch between two releases.
    pub(super) fn of(base: &Path, renderer: &str) -> Self {
        Self::at(env!("CARGO_PKG_VERSION"), base, renderer)
    }

    fn at(version: &'static str, base: &Path, renderer: &str) -> Self {
        if !version.contains('-') {
            return Self {
                version,
                renderer: String::new(),
                patch: String::new(),
            };
        }
        let renderer = renderer.replace('_', "-");
        Self {
            version,
            patch: patch(version, base, &["halogen", &renderer]),
            renderer: format!("\n{renderer} = \"{version}\""),
        }
    }

    /// What finishes the crate whose manifest is `manifest`: the renderer that its tests run on, `renderer`, unless the
    /// manifest names it, as the reason `tests` gives, the patch when the application's lock gave none, and its lock file.
    pub(super) fn notes(&self, manifest: &str, renderer: &str, tests: &str, notes: &mut Vec<Note>) {
        if self.renderer.is_empty() {
            notes.push(Note::Snippet(
                format!("Add the panel's renderer, {tests}, to the crate"),
                format!("cargo add --dev --manifest-path {manifest} {renderer}"),
            ));
        } else if self.patch.is_empty() {
            notes.push(Note::Warn(format!(
                "Halogen {} is a commit between two releases, which crates.io doesn't have: build it from that \
                 commit with a `[patch.crates-io]` section in {manifest}, such as `halogen = {{ git = \
                 \"https://github.com/halogenhq/halogen\", rev = \"<commit>\" }}`, and the same for `{}`.",
                self.version,
                renderer.replace('_', "-")
            )));
        }
        notes.push(Note::Snippet(
            "Write the crate's lock file, which its workflows build on, and commit it".into(),
            format!("cargo generate-lockfile --manifest-path {manifest}"),
        ));
    }
}

// The `[patch.crates-io]` section by which a crate builds `crates` from the commit of Halogen's repository that the
// application's `Cargo.lock`, at `base` or above it, resolves them from. Empty when the lock resolves none of them from
// git, as an application on a checkout of Halogen does.
fn patch(version: &str, base: &Path, crates: &[&str]) -> String {
    let Some(lock) = base
        .ancestors()
        .map(|directory| directory.join("Cargo.lock"))
        .find(|lock| lock.is_file())
        .and_then(|lock| std::fs::read_to_string(lock).ok())
        .and_then(|lock| toml::from_str::<Lock>(&lock).ok())
    else {
        return String::new();
    };
    let patches: Vec<String> = crates
        .iter()
        .filter_map(|name| {
            let source = lock
                .package
                .iter()
                .find(|package| package.name == *name)?
                .source
                .as_deref()?;
            let (url, rev) = git(source)?;
            Some(format!("{name} = {{ git = \"{url}\", rev = \"{rev}\" }}\n"))
        })
        .collect();
    if patches.is_empty() {
        return String::new();
    }
    format!(
        "\n# Halogen {version} is a commit between two releases, which crates.io doesn't have: the crate builds it from\n\
         # its repository until it requires a release.\n[patch.crates-io]\n{}",
        patches.concat()
    )
}

#[derive(Deserialize)]
struct Lock {
    #[serde(default)]
    package: Vec<Locked>,
}

#[derive(Deserialize)]
struct Locked {
    name: String,
    source: Option<String>,
}

// A git source is `git+<url>?<reference>#<commit>`, where the reference, such as `branch=main`, is optional.
fn git(source: &str) -> Option<(&str, &str)> {
    let (url, commit) = source.strip_prefix("git+")?.split_once('#')?;
    let url = url.split_once('?').map_or(url, |(url, _)| url);
    Some((url, commit))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_crate_builds_halogen_from_the_commit_that_the_applications_lock_holds() {
        let base = std::env::temp_dir().join(format!("halogen-unreleased-{}", std::process::id()));
        let application = base.join("application");
        fs::create_dir_all(&application).unwrap();
        fs::write(
            base.join("Cargo.lock"),
            r#"version = 4

[[package]]
name = "halogen"
version = "0.5.0-dev.0"
source = "git+https://github.com/halogenhq/halogen?branch=main#0123456789abcdef0123456789abcdef01234567"

[[package]]
name = "halogen-react"
version = "0.5.0-dev.0"
source = "git+https://github.com/halogenhq/halogen#0123456789abcdef0123456789abcdef01234567"

[[package]]
name = "serde"
version = "1.0.228"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#,
        )
        .unwrap();

        let unreleased = Unreleased::at("0.5.0-dev.0", &application, "halogen_react");
        assert_eq!(unreleased.renderer, "\nhalogen-react = \"0.5.0-dev.0\"");
        assert!(
            unreleased.patch.ends_with(
                "[patch.crates-io]\nhalogen = { git = \"https://github.com/halogenhq/halogen\", rev = \
                 \"0123456789abcdef0123456789abcdef01234567\" }\nhalogen-react = { git = \
                 \"https://github.com/halogenhq/halogen\", rev = \"0123456789abcdef0123456789abcdef01234567\" }\n"
            ),
            "{}",
            unreleased.patch
        );
        assert!(
            unreleased.patch.lines().all(|line| line.len() <= 120),
            "{}",
            unreleased.patch
        );
        let mut notes = Vec::new();
        unreleased.notes("rust/Cargo.toml", "halogen_react", "which its tests run on", &mut notes);
        assert_eq!(
            notes,
            [Note::Snippet(
                "Write the crate's lock file, which its workflows build on, and commit it".into(),
                "cargo generate-lockfile --manifest-path rust/Cargo.toml".into(),
            )]
        );

        // An application on a checkout of Halogen gives no commit, which the crate's author picks.
        fs::write(base.join("Cargo.lock"), "version = 4\n").unwrap();
        let unreleased = Unreleased::at("0.5.0-dev.0", &application, "halogen_react");
        assert_eq!(unreleased.patch, "");
        let mut notes = Vec::new();
        unreleased.notes("rust/Cargo.toml", "halogen_react", "which its tests run on", &mut notes);
        assert!(
            matches!(&notes[0], Note::Warn(warning) if warning.starts_with("Halogen 0.5.0-dev.0 is a commit") && warning.ends_with("the same for `halogen-react`.")),
            "{notes:?}"
        );

        // A release is on crates.io, as its renderer is, which `cargo add` takes.
        let released = Unreleased::at("0.5.0", &application, "halogen_react");
        assert_eq!((released.renderer.as_str(), released.patch.as_str()), ("", ""));
        let mut notes = Vec::new();
        released.notes("rust/Cargo.toml", "halogen_react", "which its tests run on", &mut notes);
        assert_eq!(
            notes[0],
            Note::Snippet(
                "Add the panel's renderer, which its tests run on, to the crate".into(),
                "cargo add --dev --manifest-path rust/Cargo.toml halogen_react".into(),
            )
        );
        let _ = fs::remove_dir_all(&base);
    }
}
