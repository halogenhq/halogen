# Publishing a Plugin

Turn a plugin into a package that works in other applications, test it, release it and add it to the plugin directory.

## Introduction

A plugin inside your application only works there. To share it, put it in a crate of its own. Such a plugin doesn't know the application that installs it, so it can't use your `User` model or your tables.

This page assumes that you know how to [build a plugin](build-a-plugin.md). It uses two examples: Maintenance banner, which shows a message above every page, and Announcements, which has a table.

## Creating the package

This command writes a complete repository under `packages/`:

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

Replace the address with your own repository. The crate is in `rust/`, and the source of the JavaScript is in `ui/`. The repository also has tests and workflows for GitHub.

You may change what the command writes:

| Option | Does |
|---|---|
| `--element` | Write a [custom element](../customization/custom-elements.md), which works with every renderer. Without it, the component is for the renderer of your panel alone. |
| `--vendor acme` | Put your name in front of the package's name. |
| `--migration` | Add a migration, for a plugin with a table. The workflow then runs the tests on SQLite, PostgreSQL, MySQL and MariaDB. |

To try the plugin in your application while you write it, [install it from this directory](index.md#install).

## Working with any application

The plugin must accept any user model. Implement `Plugin<U, P>`, where `U` is the user and `P` is the panel.

A plugin also says which version of Halogen's schema it was built for. Write the number in `SCHEMA` yourself, and don't read it from Halogen. The number is about your JavaScript, which stays the same when an application updates Halogen. Only a plugin without JavaScript may use `halogen::schema::VERSION`.

### Showing a message above every page

Maintenance banner reads its message from the environment, and shows it with a component of its own:

```rs title="rust/src/lib.rs"
use halogen::{
    AssetModule, CustomElements, HookComponent, Panel, PanelId, Plugin, RenderHook,
};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env, Section};
use laravel::foundation::{Providers, ServiceProvider};
use serde::Serialize;

const MODULE: &str = "maintenance-banner.js";

/// Settings supplied by each deployment.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    /// An absent message hides the banner.
    #[env("MAINTENANCE_BANNER_MESSAGE")]
    pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceBannerProps {
    pub message: String,
}

pub struct Banner;

impl HookComponent for Banner {
    const COMPONENT: &'static str = "MaintenanceBannerNotice";
    type Props = MaintenanceBannerProps;
}

/// Reads the crate's settings from the environment.
pub struct MaintenanceBannerServiceProvider;

impl ServiceProvider for MaintenanceBannerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}

/// A banner above each signed-in page's heading.
#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    // This version describes the prebuilt assets embedded in the crate.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = MaintenanceBannerConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(MaintenanceBannerServiceProvider);
    }

    fn register(
        &self,
        panel: Panel<U, P>,
        config: &MaintenanceBannerConfig,
    ) -> Panel<U, P> {
        let module = AssetModule::embedded(
            CustomElements,
            "maintenance-banner",
            BUNDLE,
            MODULE,
        )
        .components([Banner::COMPONENT])
        .stylesheets(["maintenance-banner.css"])
        .schema(1);
        match &config.message {
            Some(message) => panel
                .render_hook::<Banner>(
                    RenderHook::ContentBefore,
                    MaintenanceBannerProps {
                        message: message.clone(),
                    },
                )
                .asset_module(module),
            None => panel,
        }
    }
}
```

The application sets the message in `MAINTENANCE_BANNER_MESSAGE`. If it is missing, there is no banner.

- `BUNDLE` holds the built JavaScript. The command writes it as `laravel::embed!("dist")`.
- `VERSION` lets [`halogen:doctor`](../production/health-checks.md) show the release that an application uses.
- `MANIFEST_DIR` tells the tests where your JSON Schemas are.

The command writes an element that shows a fixed text. Change it to show the message:

```js {title="ui/src/maintenance-banner-notice.js"}
#render() {
    if (!this.isConnected || !this.#props) return;
    const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
    text.className = 'maintenance-banner-notice';
    text.textContent = this.#props.message;
}
```

Then describe the message in a JSON Schema:

```json {title="ui/resources/js/halogen/maintenance-banner-notice.schema.json"}
{
  "title": "MaintenanceBannerNoticeProps",
  "type": "object",
  "properties": { "message": { "type": "string" } },
  "required": ["message"],
  "additionalProperties": false
}
```

The plugin lists a stylesheet, so create it too. The application doesn't start if it is missing:

```css {title="ui/src/maintenance-banner.css"}
.maintenance-banner-notice {
    padding: calc(var(--spacing) * 4);
    background-color: var(--muted);
}
```

### Asking the user model something

Sometimes you need to know more about the user. Announcements must know who may publish, and only the application can answer that. Describe the question in a trait, and use it in your policies:

```rs title="rust/src/lib.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the announcements need from the application's user.
pub trait AnnouncementsUser: Authenticatable + Serialize {
    /// Whether the user may publish announcements to the staff.
    fn can_publish_announcements(&self) -> bool;
}

#[model]
pub struct Announcement {
    pub id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The abilities, generic over any user of the plugin's trait.
pub struct AnnouncementPolicy;

impl AnnouncementPolicy {
    pub fn view_any<U: AnnouncementsUser>(_user: &U) -> bool {
        true
    }

    pub fn create<U: AnnouncementsUser>(user: &U) -> bool {
        user.can_publish_announcements()
    }

    pub fn update<U: AnnouncementsUser>(
        user: &U,
        _announcement: &Announcement,
    ) -> bool {
        user.can_publish_announcements()
    }

    pub fn delete<U: AnnouncementsUser>(
        user: &U,
        _announcement: &Announcement,
    ) -> bool {
        user.can_publish_announcements()
    }
}

#[halogen::resource(model = Announcement, policy = AnnouncementPolicy)]
impl<U: AnnouncementsUser> halogen::ResourceHooks for AnnouncementResource<U> {
    fn form(form: Form<Announcement>) -> Form<Announcement> {
        form.components([TextInput::new(Announcement::title).required()])
    }

    fn table(table: Table<Announcement>) -> Table<Announcement> {
        table.columns([TextColumn::new(Announcement::title).searchable()])
    }
}

/// The announcements' table.
pub struct AnnouncementsServiceProvider;

impl ServiceProvider for AnnouncementsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

/// The staff's announcements, in any panel of any user of the plugin's trait.
#[derive(Default)]
pub struct Announcements;

impl<U: AnnouncementsUser, P: PanelId> Plugin<U, P> for Announcements {
    const ID: &'static str = "announcements";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(AnnouncementsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.resource::<AnnouncementResource<U>>()
    }
}
```

The application then implements the trait for its own `User` model. Explain in your README what the method must return.

### Using a model of the application

A plugin may also manage a table that the application already has, such as its tags.

Describe what you need from the model in a trait:

```rs title="rust/src/lib.rs"
use halogen::form::{Form, FormData, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::db::Builder;
use laravel::model::{Column, Model};
use laravel::routing::RouteModel;
use serde::Serialize;
use std::marker::PhantomData;

/// What the tag manager needs from the application's user.
pub trait TagManagerUser: PanelUser {
    /// Whether the user names and deletes the tags.
    fn manages_tags(&self) -> bool;
}

/// The application's tag model, which reaches the model's own API.
pub trait TagModel: Model<Key = i64> + RouteModel<Key = i64> + Serialize {
    const NAME: Column<Self, String>;

    fn query() -> Builder<Self>;

    fn create_tag(name: String)
    -> impl Future<Output = laravel::Result<Self>> + Send;

    fn rename(
        &mut self,
        name: String,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// The abilities, generic over any user and tag of the plugin's traits.
pub struct TagPolicy;

impl TagPolicy {
    pub fn view_any<U: TagManagerUser>(_user: &U) -> bool {
        true
    }

    pub fn create<U: TagManagerUser>(user: &U) -> bool {
        user.manages_tags()
    }

    pub fn update<U: TagManagerUser, T>(user: &U, _tag: &T) -> bool {
        user.manages_tags()
    }

    pub fn delete<U: TagManagerUser, T>(user: &U, _tag: &T) -> bool {
        user.manages_tags()
    }
}

#[halogen::resource(model = T, policy = TagPolicy, record_title_attribute = T::NAME)]
impl<U: TagManagerUser, T: TagModel> halogen::ResourceHooks for TagResource<U, T> {
    fn form(form: Form<T>) -> Form<T> {
        form.components([TextInput::new(T::NAME).required()])
    }

    fn table(table: Table<T>) -> Table<T> {
        table.columns([TextColumn::new(T::NAME).searchable()])
    }

    async fn create_record(
        data: FormData<T>,
        _input: &(),
        _user: &U,
    ) -> laravel::Result<T> {
        T::create_tag(data.get(T::NAME).unwrap_or_default()).await
    }

    async fn save_record(
        mut tag: T,
        data: FormData<T>,
        _input: &(),
        _user: &U,
    ) -> laravel::Result<T> {
        if let Some(name) = data.get(T::NAME) {
            tag.rename(name).await?;
        }
        Ok(tag)
    }
}

/// The tags of the model that the application names.
pub struct TagManager<T>(PhantomData<fn() -> T>);

impl<T> Default for TagManager<T> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<U: TagManagerUser, P: PanelId, T: TagModel> Plugin<U, P> for TagManager<T> {
    const ID: &'static str = "tag-manager";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.resource::<TagResource<U, T>>()
    }
}
```

The application implements the trait for its own model:

```rs title="src/admin/tags.rs"
use laravel::db::Builder;
use laravel::model::Column;
use laravel::str::Str;

impl TagModel for Tag {
    const NAME: Column<Self, String> = Tag::name;

    fn query() -> Builder<Self> {
        Tag::query()
    }

    async fn create_tag(name: String) -> laravel::Result<Self> {
        Tag::create().slug(name.slug()).name(name).await
    }

    async fn rename(&mut self, name: String) -> laravel::Result<()> {
        self.update().slug(name.slug()).name(name).await
    }

    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
        Tag::delete(self)
    }
}
```

## Adding tables

Put your migrations in `rust/database/migrations`. The service provider in the example above registers them:

```rs title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("announcements", |table| {
            table.id();
            table.string("title");
            table.timestamps();
        })
        .await
}
```

Cargo doesn't notice when you add a migration. This build script tells it to look:

```rs title="rust/build.rs"
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
```

Don't add a foreign key to a table of the application, because you don't know its name or when it is created. The application may add the key in a migration of its own, after both tables exist:

```rs title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("redirects", |table| {
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
        })
        .await
}
```

The application also chooses its database, so your tables must work on SQLite, PostgreSQL, MySQL and MariaDB. Leave the driver out of your package.

## Building the JavaScript

The packages that you need in `ui/` depend on the kind of component. For a custom element in plain JavaScript, you only need them to run its tests. If it imports a library, [set up its build](build-a-plugin.md#bundling-a-library) too:

```shell
cd ui
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
npm test
```

For a component of the panel's renderer, you need these to build it:

```sh tab="React" tab-group="renderer"
npm install --save-dev @halogenhq/react @vitejs/plugin-react vite
```

```sh tab="Svelte" tab-group="renderer"
npm install --save-dev @halogenhq/svelte @sveltejs/vite-plugin-svelte vite
```

```sh tab="Vue" tab-group="renderer"
npm install --save-dev @halogenhq/vue @vitejs/plugin-vue typescript@6 vite
```

Then copy the result into the crate. If the plugin has a component to build, this command builds it first:

```shell
npm run build
```

Commit the copied files, so that an application can install the plugin without Node.

Before a release, list the files in the crate. Check that `dist/` and the JSON Schemas are there:

```shell
cargo package --list
```

## Testing the package

The repository has a test that runs `assert_plugin_conforms` on a small application. Add tests for your own pages and routes, as [Testing Plugins & APIs](../testing/plugins-and-apis.md) shows.

Then check that the crate builds on its own, outside your application:

```shell
cargo publish --locked --dry-run --features database-sqlite
```

You may develop against a version of Halogen that isn't released yet, using a `[patch.crates-io]` section. Remove it before you release, and test again with a version that everyone can install.

### Checking new releases of Halogen

The `compatibility` workflow tests your plugin with each release of Halogen that it supports, on each pull request and every week. If your component is written for one renderer, the `renderers` input names it: `react`, `vue` or `svelte`. The command fills it in for you. A custom element doesn't need it.

The workflow installs Halogen from crates.io. It skips your crate while `rust/Cargo.toml` has a `[patch.crates-io]` section, so a green result says nothing then.

The workflow creates your plugin by itself. If the plugin asks the user model something, give it a user to work with:

```rs title="rust/src/lib.rs"
use laravel::hash::PasswordHash;
use serde::Deserialize;

/// The user whom the plugin directory's check signs in: its `Default`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl AnnouncementsUser for CheckUser {
    fn can_publish_announcements(&self) -> bool {
        true
    }
}
```

Then name that user in `.github/workflows/compatibility.yml`:

```yaml
plugin: halogen_announcements::Announcements[halogen_announcements::CheckUser]
```

## Releasing the plugin

Publish the first version by hand, because crates.io only trusts a workflow for a crate that exists. Set the version in `rust/Cargo.toml`, and run this in `rust/`:

```shell
cargo publish --locked --features database-sqlite
```

After that, allow the `release` workflow and its `release` environment under trusted publishing in the settings of the crate. A tag then publishes each version.

For every release:

1. Add a section for the version to `CHANGELOG.md`, such as `## [0.1.0]`. The workflow stops without it.
2. Set the same version in `rust/Cargo.toml`. The workflow stops if it differs from the tag.
3. Push a tag with the version, such as `v0.1.0`.

Then install the release in another application, to see that it works for someone else.

## Listing the plugin in the directory

The [plugin directory](https://halogenhq.dev/plugins) helps people find your plugin. To add yours, open a pull request in its [repository](https://github.com/halogenhq/plugins), with a `listing.toml` and a screenshot at least 1440 pixels wide.

Your README should say:

- how to install the plugin, and what the user model needs,
- which releases of Halogen and which renderers it supports,
- which licence it has,
- which data it sends to other services, if any.

Add a few screenshots, because most people look at those first.

If you fix a security problem later, add it to `advisories.toml` in the same repository, with the versions that have the problem and the one that fixes it. Also report it to RustSec, so that other tools find it.

People who run `halogen:doctor --advisories` then learn that they must update.
