# Config, features, commands and generators

## Config

A setting that the deployment decides is a field of a struct that derives `laravel::config::Section`, with `#[env(..)]`. The provider's `config` discovers the crate's sections with `config.discover(env!("CARGO_CRATE_NAME"), env)`, as a plugin crate's does. Everything else is a setter on the panel.

## Cargo features

| Feature | Default | Brings |
|---|---|---|
| `xlsx` | yes | Excel exports, and imports of `.xlsx` files |
| `generators` | yes | `halogen:install`, `halogen:stubs` and the `make:halogen-*` commands |
| `passkeys` | yes | Passkeys as a second factor |
| `search` | no | `Table::search_engine`, through laravel-rust's `search` |
| `dev-mcp` | no | `halogen:mcp`, the docs that it searches and the test kit's `DevMcp` |
| `testing` | no | The test kit's `FakeIdentityProvider`, and with `passkeys` its `FakeAuthenticator` |

A host enables `testing` in its dev-dependencies, and `dev-mcp` on the command that starts the server. A command, its dependency and its code sit behind the feature. Check the crate without its defaults too (`cargo clippy -p halogen --no-default-features --lib --tests`), which CI runs.

## Commands

The commands are `#[command]` functions in `rust/halogen/src/console/`, which the discovery registers:

| Command | Does |
|---|---|
| `halogen:doctor` | Reports what a panel's boot can't know, such as a missing index or an unused key |
| `halogen:prune` | Deletes what the panel's retention settings let go and runs what each plugin passed to `Panel::on_prune`, one run at a time on the servers that share a cache store. `SharedServiceProvider` puts it on the schedule once for all panels |
| `halogen:forget-user` | Erases a user from every store of the panels of their type, as `accounts::forget_user` does, and exits with 1 where a store written by hand has no `forget_user` |
| `halogen:ssr` | Writes the renderer's server module, the panels' messages and their versions to `bootstrap/ssr`, for the panels with `Panel::ssr` |
| `halogen:openapi` | Writes an API's OpenAPI document (`--panel`, `--output`) |
| `halogen:down`, `halogen:up` | Hold the panels' requests and let them in again, through a marker in the cache |
| `halogen:mcp` | Serves the docs, the declarations and the doctor to a coding agent over stdio, where `APP_ENV` is `local` or `testing` |
| `halogen:install` | Writes the admin panel, the user command, the agents' skill and the features that its flags name, and prints the steps that are left |
| `halogen:stubs` | Copies Halogen's and the renderer's templates to `stubs/halogen` |
| `make:halogen-*` | One per `console/make_*.rs` |

- `make:halogen-user` isn't Halogen's. The installer writes it into the application, which owns its user model.
- `halogen` registers no migration. `halogen:install` copies each optional feature's migration and models into the host (`console/install/features.rs`).
- `halogen:ssr` keeps an `app.js` that the application wrote, whose server hands Halogen's pages to `halogen.js`. The doctor compares what it wrote with the panel's version, messages and renderer.
- `halogen:down` refuses a cache store that other processes can't read.
- `halogen:mcp` runs each call in an `Application::scope` of its own. The tools are in `dev_mcp/`, over each panel's `DevelopmentPanel`, and the macro writes `ResourceDevelopment` only under the feature. Their names, schemas and messages are `conformance/dev-mcp`'s, the same in Go.

## Generators

Every `make:halogen-*` command flattens the shared `Flags` (`console/project.rs`): `--model`, `--path` and `-F/--force`. A command refuses the ones that mean nothing to it. A resource and a relation manager read the model's fields with syn and refine them with its table from the database. Without the table, the command warns and writes from the model alone.

A generator does all of the work that has one right answer:

- It writes its files through `Project::render`, formats Rust with the application's own rustfmt settings, and refuses to overwrite a file without `--force`.
- It declares and exports the module, and adds the call to the panel, the resource or the dashboard.
- It writes a panel's tests as the modules of one program, `tests/<panel>/main.rs` (`Project::test_file` and `declare_test`), since Cargo links each file directly in `tests/` on its own.
- It prints what is left, as a `Note`: `Done`, `Warn` or `Snippet`, the code that it couldn't place.

`console/edit.rs` edits the host's Rust:

- syn finds the place and proc-macro2's byte ranges give its offsets, so the rest of the file keeps its text.
- An edit that the file already has returns the source unchanged, so a second run adds nothing.
- An edit that finds no place returns `None`, and the command prints the code instead.
- `add_to_panel` puts a call after the last one of the same method, else after the panel's registrations.

A component's generator writes three files and a registration:

- the Rust type in `src/admin/components/`, its props' schema in `resources/js/halogen/{name}.schema.json`, and the component, from the renderer's stub or as a custom element with `--element`;
- the registration in `resources/js/halogen-extensions.ts`, or in `public/halogen/elements.js` for an element, with the panel's `.asset_module(..)`;
- and the first time, `vite.halogen.config.ts`. `console/package_scripts.rs` adds the `build:halogen`, `watch:halogen` and `types:halogen` scripts and puts the build at the end of the application's `build`, by the cases of `conformance/vectors/package-scripts.json`. It leaves the `npm install` to the developer and prints it.

## Stubs

- **Halogen's** are in `console/stubs/`, listed by `NAMES` in `console/stub/mod.rs`. They hold Rust, migrations and custom elements. Those in `console/stubs/plugin/` are the files that a plugin's repository has the same in every language, so `go/console/stubs/plugin/` holds the same bytes and `npm run copies:check` compares the two. What one implementation adds to such a file, its job of `release.yml` for one, is a part of its own, `plugin.crate.*` here and `plugin.module.*` in Go. Each language's generator writes its own entry into `readme_languages`, `advisory_languages`, `contributing_*`, `dependabot_languages` and `compatibility_languages`, and a repository of several languages holds one entry of each, so another language joins as an entry.
- **A renderer's** are its `STUBS`, under the contract's names: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. Their source is `packages/react/stubs`, where the renderer's own tests compile them.
- **An application's copy** in `stubs/halogen/` wins over both.
- A stub's placeholders are `{{ name }}`. A template that only one command fills belongs to that command's file.

Each generator's output is tested beside it in `console/`. `rust/halogen/tests/console.rs` runs the commands as an application does, `rust/examples/demo/tests/generate.rs` runs `make:halogen-resource` on The Forge's tables, and the `first-install` job of `nightly.yml` compiles what they write in a real application.

## The skill that a host gets

`halogen:install` writes `rust/halogen/resources/agents/halogen/SKILL.md` to the host's `.agents/skills/halogen/`. It teaches an application's agents the panel and links each topic to the docs' Markdown on halogenhq.dev. A docs page that moves changes its link here.
