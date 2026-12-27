//! The templates of every file that a generator writes, and of the parts that only some of them have,
//! with `halogen:stubs`, which copies them into the application so that it can change what the
//! generators write. Halogen's own templates write Rust and the custom elements that every renderer
//! hosts; the renderer's write its components, its pages, the asset module's build and the theme
//! ([`Renderer::STUBS`](crate::Renderer::STUBS)).

pub(super) mod resource;

use std::collections::{BTreeMap, BTreeSet};

use laravel::console::{Console, command};
use laravel::embed::Embedded;
use laravel::prelude::Inject;

use super::project::{Note, Project, report};
use crate::renderer::PanelRenderer;

/// Where `halogen:stubs` copies the templates, which a generator prefers to its own.
const DIRECTORY: &str = "stubs/halogen";

/// Halogen's own templates. A `{{ key }}` is a value that the generator fills in.
const TEMPLATES: Embedded = laravel::embed!("src/console/stubs");

/// The names of [`TEMPLATES`], which an [`Embedded`] doesn't list.
const NAMES: [&str; 159] = [
    "action.bulk.rs.stub",
    "action.bulk.test.rs.stub",
    "action.input.rs.stub",
    "action.page.rs.stub",
    "action.page.test.rs.stub",
    "action.rs.stub",
    "action.test.rs.stub",
    "cluster.rs.stub",
    "component.hook.rs.stub",
    "component.rs.stub",
    "component.schema.json.stub",
    "component.value.schema.json.stub",
    "component.widget.rs.stub",
    "dashboard.rs.stub",
    "element.column.js.stub",
    "element.entry.js.stub",
    "element.field.js.stub",
    "element.hook.js.stub",
    "element.page.js.stub",
    "element.widget.js.stub",
    "elements.js.stub",
    "extensions.ts.stub",
    "icon-set.crate.ci.yml.stub",
    "icon-set.crate.readme.md.stub",
    "icon-set.crate.rs.stub",
    "icon-set.crate.test.rs.stub",
    "icon-set.crate.toml.stub",
    "migration.access-tokens.rs.stub",
    "migration.activity-log.rs.stub",
    "migration.collaboration-drafts.rs.stub",
    "migration.conversations.rs.stub",
    "migration.dashboard-layouts.rs.stub",
    "migration.discussion-messages.rs.stub",
    "migration.imported-rows.rs.stub",
    "migration.notifications.rs.stub",
    "migration.oauth.rs.stub",
    "migration.saved-views.rs.stub",
    "migration.workflow.rs.stub",
    "model.access-token.rs.stub",
    "model.activity-entry.rs.stub",
    "model.collaboration-draft.rs.stub",
    "model.conversation-message.rs.stub",
    "model.conversation.rs.stub",
    "model.dashboard-layout.rs.stub",
    "model.database-notification.rs.stub",
    "model.discussion-message.rs.stub",
    "model.oauth-authorization-code.rs.stub",
    "model.oauth-client.rs.stub",
    "model.oauth-consent.rs.stub",
    "model.oauth-identity.rs.stub",
    "model.oauth-token.rs.stub",
    "model.saved-view.rs.stub",
    "model.screen.rs.stub",
    "page.custom.rs.stub",
    "page.form.rs.stub",
    "page.form.test.rs.stub",
    "page.profile.rs.stub",
    "page.read-only.rs.stub",
    "page.registration.rs.stub",
    "page.rs.stub",
    "page.tenant-profile.rs.stub",
    "page.tenant-registration.rs.stub",
    "page.test.rs.stub",
    "panel.admin.rs.stub",
    "panel.rs.stub",
    "panel.test.rs.stub",
    "plugin.crate.build.rs.stub",
    "plugin.crate.ci.test.engines.yml.stub",
    "plugin.crate.ci.test.yml.stub",
    "plugin.crate.ci.yml.stub",
    "plugin.crate.compatibility.yml.stub",
    "plugin.crate.contributing.databases.md.stub",
    "plugin.crate.contributing.engines.md.stub",
    "plugin.crate.contributing.first-release.md.stub",
    "plugin.crate.contributing.md.stub",
    "plugin.crate.contributing.release.md.stub",
    "plugin.crate.deny.toml.stub",
    "plugin.crate.dependabot.yml.stub",
    "plugin.crate.gitignore.stub",
    "plugin.crate.migration.rs.stub",
    "plugin.crate.migrations.rs.stub",
    "plugin.crate.readme.database.md.stub",
    "plugin.crate.readme.language.md.stub",
    "plugin.crate.readme.md.stub",
    "plugin.crate.register-migrations.rs.stub",
    "plugin.crate.release.check.yml.stub",
    "plugin.crate.release.yml.stub",
    "plugin.crate.rs.stub",
    "plugin.crate.security.md.stub",
    "plugin.crate.test.rs.stub",
    "plugin.crate.toml.stub",
    "plugin.notice.rs.stub",
    "plugin.register.element.rs.stub",
    "plugin.register.rs.stub",
    "plugin.rs.stub",
    "plugin.test.rs.stub",
    "plugin/changelog.md.stub",
    "plugin/compatibility.yml.stub",
    "plugin/contributing.element.md.stub",
    "plugin/contributing.icon-set.md.stub",
    "plugin/contributing.md.stub",
    "plugin/contributing.renderer.md.stub",
    "plugin/contributing.theme.md.stub",
    "plugin/dependabot.ui.yml.stub",
    "plugin/dependabot.yml.stub",
    "plugin/elements.test.ts.stub",
    "plugin/entry.ts.stub",
    "plugin/gitignore.stub",
    "plugin/icons.json.stub",
    "plugin/license.stub",
    "plugin/module.element.js.stub",
    "plugin/module.renderer.js.stub",
    "plugin/package.copy.json.stub",
    "plugin/package.element.json.stub",
    "plugin/package.renderer.json.stub",
    "plugin/readme.md.stub",
    "plugin/release.yml.stub",
    "plugin/security.md.stub",
    "plugin/stylelint.config.mjs.stub",
    "plugin/theme.contributing.first-release.md.stub",
    "plugin/theme.contributing.release.md.stub",
    "plugin/theme.css.stub",
    "plugin/theme.package.copy.json.stub",
    "plugin/theme.package.json.stub",
    "plugin/theme.package.readme.md.stub",
    "plugin/theme.release.check.yml.stub",
    "plugin/theme.release.yml.stub",
    "plugin/theme.ui.yml.stub",
    "plugin/ui.yml.stub",
    "plugin/zizmor.yml.stub",
    "policy.admin.rs.stub",
    "policy.admin.verified.rs.stub",
    "policy.rs.stub",
    "policy.view.rs.stub",
    "relation-manager.links.rs.stub",
    "relation-manager.rs.stub",
    "resource.export.rs.stub",
    "resource.import.rs.stub",
    "resource.panel.test.rs.stub",
    "resource.relation-managers.rs.stub",
    "resource.rs.stub",
    "resource.test.rs.stub",
    "theme.crate.ci.yml.stub",
    "theme.crate.readme.md.stub",
    "theme.crate.rs.stub",
    "theme.crate.test.rs.stub",
    "theme.crate.toml.stub",
    "user-command.enum.argument.rs.stub",
    "user-command.enum.value.rs.stub",
    "user-command.flag.argument.rs.stub",
    "user-command.name.argument.rs.stub",
    "user-command.name.prompt.rs.stub",
    "user-command.rs.stub",
    "user-command.verified.argument.rs.stub",
    "widget.chart.model.rs.stub",
    "widget.chart.rs.stub",
    "widget.stats.model.rs.stub",
    "widget.stats.rs.stub",
    "widget.table.rs.stub",
];

/// Copy the templates of `halogen:install` and the `make:halogen-*` generators, Halogen's and the panel's
/// renderer's, to `stubs/halogen`, where the generators read them from instead of their own.
#[command("halogen:stubs")]
pub(super) async fn publish_stubs(
    renderer: Inject<PanelRenderer>,
    /// Overwrite the templates that `stubs/halogen` has already.
    #[arg(short = 'F', long)]
    force: bool,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    report(console, publish(&Project { base: &base }, &renderer, force))
}

/// Writes each template that the application hasn't got, or with `force`, every template.
fn publish(project: &Project, renderer: &PanelRenderer, force: bool) -> Result<Vec<Note>, String> {
    let mut written = 0;
    let stubs = NAMES.into_iter().map(|name| (name.to_owned(), builtin(name)));
    for (name, stub) in stubs.chain(renderer.stubs()) {
        let file = format!("{DIRECTORY}/{name}");
        if project.exists(&file) && !force {
            continue;
        }
        project.write(&file, stub)?;
        written += 1;
    }
    Ok(vec![Note::Done(if written == 0 {
        format!("{DIRECTORY} has every template already. Pass --force to replace them with Halogen's.")
    } else {
        format!(
            "Copied {written} templates to {DIRECTORY}. `halogen:install` and the `make:halogen-*` commands write from \
             them."
        )
    })])
}

impl Project<'_> {
    /// The template `name` with its `values`: the application's copy in `stubs/halogen`, or else
    /// Halogen's own.
    pub(super) fn render(&self, name: &str, values: &[(&str, &str)]) -> String {
        match self.read(&format!("{DIRECTORY}/{name}")) {
            Ok(stub) => render(&stub, values),
            Err(_) => render(builtin(name), values),
        }
    }

    /// The renderer's template of the contract's `name`, such as `component.field`, with its `values`:
    /// the application's copy in `stubs/halogen`, or else the renderer's own.
    pub(super) fn render_for(&self, renderer: &PanelRenderer, name: &str, values: &[(&str, &str)]) -> String {
        let (file, stub) = renderer
            .stub(name)
            .unwrap_or_else(|| panic!("the renderer `{}` has no template `{name}`", renderer.id()));
        match self.read(&format!("{DIRECTORY}/{file}")) {
            Ok(stub) => render(&stub, values),
            Err(_) => render(stub, values),
        }
    }
}

/// Halogen's own template `name`.
pub(super) fn builtin(name: &str) -> &'static str {
    TEMPLATES
        .get(name)
        .and_then(|stub| std::str::from_utf8(stub).ok())
        .unwrap_or_else(|| panic!("Halogen has no template `{name}`"))
}

/// Replaces each `{{ key }}` of `stub` with its value.
fn render(stub: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(stub.to_owned(), |out, (key, value)| {
        out.replace(&format!("{{{{ {key} }}}}"), value)
    })
}

/// The `use` lines of a generated file: the items that it imports, by their module.
#[derive(Debug, Default)]
pub(super) struct Uses(BTreeMap<String, BTreeSet<String>>);

impl Uses {
    pub(super) fn add(&mut self, module: &str, item: &str) {
        self.0.entry(module.to_owned()).or_default().insert(item.to_owned());
    }

    /// How the file names `item` of `module`: as it imports it, or by its path when `taken` or another
    /// module's import has its name.
    pub(super) fn name(&mut self, module: &str, item: &str, taken: &[&str]) -> String {
        let is_imported = |(other, items): (&String, &BTreeSet<String>)| other != module && items.contains(item);
        if taken.contains(&item) || self.0.iter().any(is_imported) {
            return format!("{module}::{item}");
        }
        self.add(module, item);
        item.to_owned()
    }

    /// The lines of the other crates, then those of the application.
    pub(super) fn lines(&self) -> String {
        let (own, others): (Vec<_>, Vec<_>) = self.0.iter().partition(|(module, _)| module.starts_with("crate::"));
        let lines = |uses: Vec<(&String, &BTreeSet<String>)>| -> String {
            uses.into_iter()
                .map(|(module, items)| format!("use {};\n", use_path(module, items)))
                .collect()
        };
        format!("{}\n{}", lines(others), lines(own)).trim().to_owned()
    }
}

/// What a `use` of `items` from `module` names: `module::Item`, or `module::{A, B}` of several.
pub(super) fn use_path<S: AsRef<str>>(module: &str, items: impl IntoIterator<Item = S>) -> String {
    let items: Vec<S> = items.into_iter().collect();
    let items: Vec<&str> = items.iter().map(AsRef::as_ref).collect();
    match items.as_slice() {
        [one] => format!("{module}::{one}"),
        many => format!("{module}::{{{}}}", many.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::scratch::Scratch;
    use super::*;
    use crate::renderer::fixture::Fixture;

    #[test]
    fn a_stub_fills_its_placeholders() {
        assert_eq!(
            render(
                "impl {{ name }} {}\n// {{ name }} of {{ model }}\n",
                &[("name", "PostResource"), ("model", "Post")]
            ),
            "impl PostResource {}\n// PostResource of Post\n"
        );
    }

    #[test]
    fn every_template_is_listed() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/console/stubs");
        let mut files: Vec<String> = [root.clone(), root.join("plugin")]
            .iter()
            .flat_map(|directory| std::fs::read_dir(directory).unwrap())
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .map(|path| path.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/"))
            .collect();
        files.sort();
        assert_eq!(files, NAMES);
    }

    #[test]
    fn the_applications_copy_of_a_stub_wins() {
        let scratch = Scratch::new(&[]);
        let project = scratch.project();
        let cluster = |project: &Project| project.render("cluster.rs.stub", &[]);
        assert_eq!(cluster(&project), builtin("cluster.rs.stub"));

        let renderer = PanelRenderer::of::<Fixture>();
        let notes = publish(&project, &renderer, false).unwrap();
        assert_eq!(
            notes,
            [Note::Done(format!(
                "Copied {} templates to stubs/halogen. `halogen:install` and the `make:halogen-*` commands write from \
                 them.",
                NAMES.len() + renderer.stubs().count()
            ))]
        );
        for name in NAMES {
            assert_eq!(scratch.read(&format!("stubs/halogen/{name}")), builtin(name), "{name}");
        }
        // The renderer's, by their contract's names, with a component's and a page's in its extension.
        assert_eq!(
            scratch.read("stubs/halogen/component.field.js.stub"),
            renderer.stub("component.field").unwrap().1
        );
        assert!(scratch.exists("stubs/halogen/page.custom.js.stub"));

        scratch.write("stubs/halogen/theme.css.stub", "/* {{ build }} */\n");
        assert_eq!(
            project.render_for(&renderer, "theme.css", &[("build", "ours")]),
            "/* ours */\n"
        );
        scratch.write("stubs/halogen/cluster.rs.stub", "// ours {{ cluster }}\n");
        assert_eq!(cluster(&project), "// ours {{ cluster }}\n");
        // Publishing again keeps the application's copies, unless forced.
        publish(&project, &renderer, false).unwrap();
        assert_eq!(cluster(&project), "// ours {{ cluster }}\n");
        publish(&project, &renderer, true).unwrap();
        assert_eq!(cluster(&project), builtin("cluster.rs.stub"));
    }

    #[test]
    fn the_uses_of_other_crates_come_first() {
        let mut uses = Uses::default();
        uses.add("crate::models", "Post");
        uses.add("laravel::auth", "Access");
        uses.add("halogen", "Action");
        uses.add("crate::models", "Author");
        uses.add("halogen::testing::prelude", "*");
        assert_eq!(
            uses.lines(),
            "use halogen::Action;\nuse halogen::testing::prelude::*;\nuse laravel::auth::Access;\n\nuse \
             crate::models::{Author, Post};"
        );
    }
}
