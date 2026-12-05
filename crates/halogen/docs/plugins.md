# Plugins and custom components

- [Introduction](#introduction)
- [Asset modules](#asset-modules)
- [Custom fields, columns and entries](#custom-fields-columns-and-entries)
- [Custom pages](#custom-pages)
- [Render hooks](#render-hooks)
- [Writing a plugin](#writing-a-plugin)
- [What the boot checks](#what-the-boot-checks)

## Introduction

Halogen renders its fields, columns, entries, widgets and pages with the React bundle that the crate carries, so an application needs no Node for them. When the panel needs something that Halogen doesn't have, such as a map, the application writes the component in React, in an ES module of its own that the panel loads beside its bundle. A Rust struct types what the component receives, and ts-rs exports that struct to TypeScript, so the server and the component read one type.

Custom components, render hooks and `halogen::TS` come with the crate's `custom-components` feature, which is on by default (see [Cargo features](installation.md#cargo-features)). A plugin packages resources, pages, navigation items, render hooks and asset modules under one ID, for one application or for many.

## Asset modules

An asset module is the application's ES module of components. `Panel::asset_module("/build/halogen-extensions.js")` loads it before the first page of the panel's layout, and the module registers what it brings by name:

- `registerHalogenComponent` registers the components of custom fields, columns, entries and widgets, and of render hooks;
- `registerHalogenPage` registers the page components of custom pages, by a loader;
- `registerHalogenIcon` registers the icons that `Icon::custom` names (see [Icons](panel.md#icons)).

```js
import { lazy } from 'react';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';

registerHalogenComponent('MapPicker', lazy(() => import('./halogen/map-picker.js')));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
```

`lazy` and a dynamic `import()` load each component the first time a page shows it, so the module itself stays small. Registering a name twice throws, and so does a component name of Halogen's own or a page in its `Halogen/` namespace.

The page maps `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@halogenhq/react/registry` to the panel's own copies with an import map. Build the module with those left external, and its components share the panel's React, its Inertia router, its form state, its registry and its UI primitives. Leave `@ui-sdk` external too, for the reason given in [What a component builds with](#what-a-component-builds-with). An application with a frontend build writes the module in TypeScript, typed by the `.gen.ts` files that `cargo test` exports, and builds it with Vite's library mode:

```ts
// vite.halogen.config.ts, built with `vite build --config vite.halogen.config.ts`
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [react()],
    build: {
        outDir: 'public/build',
        emptyOutDir: false,
        lib: { entry: 'resources/js/halogen-extensions.ts', formats: ['es'], fileName: 'halogen-extensions' },
        rolldownOptions: {
            external: ['react', 'react/jsx-runtime', 'react-dom', '@inertiajs/react', /^@halogenhq\/react/, /^@ui-sdk\//],
        },
    },
});
```

The Forge writes its module and components by hand as plain ES modules in `public/build`, so it runs without a JavaScript build.

The module is a file of the `public` directory, and the panel won't start without it. Halogen's own script, which carries the page's nonce, imports it, and the strict Content Security Policy's `'strict-dynamic'` trusts what a trusted script loads, so the module needs no source added to the policy.

The page asks for the module at a URL that carries its version, as `/build/halogen-extensions.js?id=…`. The version hashes the module, every file it imports by a relative path, such as `./halogen/calendar.js`, and whatever those import in turn; the panel reads them once, or on every request while `APP_DEBUG` is on. The import map points each imported file at its own content hash as well. Together with the hashes of Halogen's bundle, its fonts and the page's stylesheet, the modules' versions make up the panel's Inertia version, so any deploy that changes the module, or just one file behind it, reloads the pages that browsers have open, and no page ever runs a stale file. The panel names the module's URL, so build it under a fixed name; its chunks may carry hashes in their names, as Vite gives them, or not.

### What a component builds with

`@halogenhq/react` gives the module's components what the panel's own pages use:

- the panel's UI primitives, such as `Button`, `Card`, `Badge`, `Dialog` and `Popover`, so a component looks like the panel's in both modes and in its accent (see [UI primitives](panel.md#ui-primitives));
- the formatter of the panel's columns and entries. `formatDate('dateTime', meetup.startsAt, { timeZone: useTimeZone() })` returns a moment's `text` in the viewer's language and the [panel's time zone](panel.md#time-zones), its `machine` form for `<time dateTime>` and its `full` form for a tooltip, and `formatNumber(fee, { currency: 'VND' })` returns an amount as money;
- the translator, the panel's hooks, and the types of what each kind of component receives: `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`, `CustomWidgetProps`, `CustomPageProps` and `RenderHookProps`, each typed by the props that ts-rs exports.

The primitives are built on UI SDK, whose core keeps the page's one stack of open layers: it decides which popup Escape or an outside click closes, where the focus returns, and whose shortcuts run. Composed from `@halogenhq/react`, a component's popover inside one of the panel's dialogs joins that stack, so Escape closes the popover and leaves the dialog open, and closing the popover returns the focus inside the dialog. A component never imports `@ui-sdk/react` or `@ui-sdk/core` itself. The page maps no UI SDK module, so either one would be bundled into the asset module as a second copy of the core, while UI SDK asks for one copy per page, and it would tie the module to a UI SDK beta that the panel moves past when Halogen upgrades. Leaving `@ui-sdk` external, as the configuration above does, makes such an import fail as the module loads, before it can run.

The Tailwind utilities that the components use compile into the panel's [custom theme](panel.md#custom-theme), together with Halogen's stylesheet and against its tokens, and the panel loads the theme in place of its own stylesheet.

`laravel make:halogen-component MapPicker` writes a custom field in `src/admin/components/map_picker.rs`, its React component in `resources/js/halogen/components/map-picker.tsx`, and its registration in `resources/js/halogen-extensions.ts`; `--column` and `--entry` write a column or an entry instead. `laravel make:halogen-page Calendar --react` writes a custom page.

## Custom fields, columns and entries

A custom field is a form field whose control is a component of the asset module. Its type implements `CustomField` with the component's name and the type of its props, which derives ts-rs's `TS` through `halogen::TS`. The Forge's venues pick their place on a map:

```rust
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `MapPicker` control receives besides its field's props.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/map-picker.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct MapPickerProps {
    /// The point that the picker starts from, as latitude and longitude.
    pub center: [f64; 2],
    pub zoom: u8,
}

/// A venue's place on the map, as `{ "lat": .., "lng": .. }`.
pub struct MapPicker;

impl CustomField for MapPicker {
    const COMPONENT: &'static str = "MapPicker";
    type Props = MapPickerProps;
}
# fn main() {}
```

`MapPicker::new(Venue::location, MapPickerProps { center: [21.0285, 105.8542], zoom: 12 })` then builds a field that takes `label`, `required`, conditions and every other option of a field. Only its control is custom: the server still validates it with its rules, evaluates its conditions and visibility, and decodes its value into the column's type before the write. The component receives the field's schema, with the props as `component.props`, and its current `value`, and calls `onChange` with the JSON that the column decodes from. The `id`, `ariaDescribedBy`, `error` and `disabled` props wire it up as a labelled control, while the panel draws its label, helper text and error.

A table's cells and a View page's entries take components the same way, through `CustomColumn` and `CustomEntry`. The Forge's venues list links each venue's coordinates to the map, and a venue's View page shows them on a static map:

```rust
# use app::*;
use halogen::custom::CustomColumn;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use serde::Serialize;

use crate::models::{Venue, VenuePolicy};

#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/location.gen.ts")]
pub struct LocationProps {
    pub zoom: u8,
}

pub struct LocationColumn;

impl CustomColumn for LocationColumn {
    const COMPONENT: &'static str = "LocationColumn";
    type Props = LocationProps;
}

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((
            TextColumn::new(Venue::name).sortable().searchable(),
            LocationColumn::new(Venue::location, LocationProps { zoom: 15 }).label("Location"),
        ))
    }
}
# fn main() {}
```

A cell's component receives the cell's value and its record, with the props as `column.props`; an entry's receives the record's value, with the props as `component.props`. Widgets can be custom too: a widget whose `Content` implements `CustomWidget`, with a `COMPONENT`, renders through the module, and its component receives the content as `data` (see [Widgets](panel.md#widgets)). The Forge's dashboard shows the next meetup and its venue's map this way.

## Custom pages

Some pages are not forms at all, such as The Forge's calendar of the month's published posts and meetups. A custom page hands its content to a component of the asset module, which renders inside the panel's layout. Its type implements `CustomPage`: constants place it in the panel, `authorize` decides who may open it, and `props` computes what the component receives, a struct that ts-rs exports. `.custom_page::<CalendarPage>()` registers it:

```rust
# use app::*;
use std::future::Future;

use halogen::custom::CustomPage;
use halogen::i18n::timezone;
use halogen::{HasLabel, Icon, Width};
use laravel::auth::{Ability, Access};
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::models::{Post, User};
use crate::policies::AdminPolicy;

/// What the `Calendar` page component receives as `props`.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/calendar.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarProps {
    /// The month shown, as `2026-12`.
    pub month: String,
    /// The titles of the month's published posts.
    pub posts: Vec<String>,
}

pub struct CalendarPage;

impl CustomPage for CalendarPage {
    type User = User;
    type Props = CalendarProps;

    const COMPONENT: &'static str = "Calendar";
    const SLUG: &'static str = "calendar";
    const TITLE: &'static str = "Calendar";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Calendar);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = Some(&Desk::Newsroom);
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The posts are those the user reaches on the posts list, so a writer sees only their own, and
    /// the month is the one of the panel's time zone.
    async fn props(user: &User) -> laravel::Result<CalendarProps> {
        let zone = timezone();
        let first = laravel::now().timestamp().to_zoned_datetime(zone.clone()).date().first_of_month();
        let start = |day: civil::Date| -> laravel::Result<Timestamp> {
            Ok(day.to_zoned_datetime(zone.clone())?.start_of_day()?.timestamp())
        };
        let (from, to) = (start(first)?, start(first.plus(1.month()))?);
        let posts = PostResource::query(Post::query(), user)
            .filter(Post::published.eq(true))
            .filter(Post::published_at.ge(from) & Post::published_at.lt(to))
            .get()
            .await?;
        Ok(CalendarProps {
            month: first.format("%Y-%m"),
            posts: posts.into_iter().map(|post| post.title).collect(),
        })
    }
}
# fn main() {}
```

The page answers at `{panel}/{SLUG}`. Its sidebar item sits in a [navigation group](panel.md#navigation) such as The Forge's `Desk::Newsroom`, and `NAVIGATION_LABEL`, `NAVIGATION_SORT` and `SHOULD_REGISTER_NAVIGATION` place it as a schema page's arguments do. `navigation_badge(user)` adds a badge that loads after the page; The Forge's calendar counts the meetups of the coming week. Users whom `authorize` refuses don't see the item, and get a `403` with the refusal's message if they open the URL.

The layout renders the `TITLE` as the heading and the component below it, which receives the `props` and the page's `title`. The content takes the width that `MAX_CONTENT_WIDTH` gives it, or else the panel's [content width](panel.md#layout); The Forge's month grid takes the full window. Through a `layout` property, a component may also hand the layout its breadcrumbs and header actions, as Halogen's own pages do. Moving to or from the page replaces only the content, so the sidebar stays mounted, as between Halogen's own pages. A component named in Halogen's own `Halogen/` namespace fails the boot.

## Render hooks

Some components belong to no field or page but to the layout around every page, such as a support chat or a link to single sign-on. A render hook places a component of an asset module at one of the layout's fixed places, with typed props:

| Hook | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`, for `<meta>`, `<link>` and `<title>`. |
| `BodyEnd` | At the end of the document's body, such as a support chat. |
| `LoginFormBefore`, `LoginFormAfter` | Above and below the login form, such as a link to single sign-on. |
| `SidebarNavStart`, `SidebarNavEnd` | At the start and the end of the sidebar's navigation. |
| `ContentBefore`, `ContentAfter` | Above each page's heading, and below its content. |
| `UserMenuBefore`, `UserMenuAfter` | Above and below the user menu. |

The component's type implements `HookComponent`, which names its `COMPONENT` and its `Props`. `Panel::render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, props)` adds it to the hook, after any components that the hook holds already. The document's hooks and the login form's render for guests as well, which makes their props public; the others reach only the users whom the panel lets in. The Redirects plugin in [Writing a plugin](#writing-a-plugin) renders a notice at the end of the sidebar's navigation.

## Writing a plugin

A plugin is a type that implements `Default` and `Plugin<User>`:

- its `ID`, unique among the panel's plugins;
- the `SCHEMA` version it was built for, `halogen::schema::VERSION` as its crate compiled it;
- its `Config`, a section of the application's configuration;
- `register`, which adds what the plugin brings with the panel's own builder methods.

The panel constructs the plugin with `Default`, so a plugin has no fields to set in code: its settings come from its config section, which each deploy sets. The Forge's Redirects plugin keeps the old links of renamed posts working. A post's slug follows its headline, so without the plugin a better headline would break every link that readers and search engines hold to the post.

```rust
# use app::*;
use halogen::{AssetModule, HookComponent, Icon, NavigationItem, Panel, Plugin, RenderHook};
use laravel::config::Section;
use laravel::embed::Embedded;
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::plugins::redirects::{CheckLinkPage, RedirectResource};
use crate::models::{RedirectPolicy, User};

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct RedirectsConfig {
    /// Where the website serves a post, before its slug.
    #[env("REDIRECTS_POST_PATH", default = "/posts/")]
    pub post_path: String,
}

#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/redirects-notice.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct RedirectsNoticeProps {
    pub post_path: String,
}

/// The notice at the end of the sidebar's navigation that a renamed post keeps its old link.
pub struct RedirectsNotice;

impl HookComponent for RedirectsNotice {
    const COMPONENT: &'static str = "RedirectsNotice";
    type Props = RedirectsNoticeProps;
}

#[derive(Default)]
pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = RedirectsConfig;

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        panel
            .resource::<RedirectResource>()
            .page::<CheckLinkPage>()
            .navigation_item(
                NavigationItem::new("Search Console")
                    .url("https://search.google.com/search-console")
                    .open_url_in_new_tab()
                    .icon(Icon::SearchCheck)
                    .group(Desk::Administration)
                    .visible(RedirectPolicy::create),
            )
            .render_hook::<RedirectsNotice>(
                RenderHook::SidebarNavEnd,
                RedirectsNoticeProps {
                    post_path: config.post_path.clone(),
                },
            )
            .asset_module(AssetModule::embedded("redirects", BUNDLE, "redirects.js").components([RedirectsNotice::COMPONENT]))
    }
}

/// The plugin's built bundle, which the binary carries.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/redirects/dist");
# fn main() {}
```

An application installs the plugin with `Panel::new(..).plugin::<Redirects>()`. Plugins register with the panel, in the order they were added, once the application's configuration is final, so each `register` receives its section; a plugin may add another plugin, which registers after it. The section is a struct that derives `laravel::config::Section`, whose fields read the environment, as `REDIRECTS_POST_PATH` does. The application discovers the sections of the plugins in its own crate with its own. A plugin crate discovers its section in its service provider's `config`, with `config.discover(env!("CARGO_CRATE_NAME"), env)`, and the application adds that provider.

A plugin carries its asset module in its binary. `laravel::embed!` embeds the built bundle's directory, and `AssetModule::embedded("redirects", BUNDLE, "redirects.js")` serves it at `/vendor/redirects/`, as a package's assets are served, so the application copies nothing into `public`. The module imports its chunks by relative paths, and the import map loads the module and every chunk at the embedded file's content hash, which joins the panel's Inertia version. A plugin's bundle leaves the same modules external as an application's, UI SDK among them, and its components build on `@halogenhq/react` as an application's do. `.components([..])` and `.pages([..])` declare what the module registers, so the boot can check that every component the plugin renders has a module behind it.

Beyond the panel's builder, a plugin may listen to the panel's [write events](resources.md#transactions-and-write-events), which every resource's writes dispatch. The Redirects plugin records a renamed post's old link inside the transaction of the save that renamed it.

`laravel make:halogen-plugin Redirects` starts a plugin inside the application, in `src/admin/plugins/redirects.rs`, with an empty config section, and adds it to the panel. `--crate` starts a plugin crate under `packages/` instead, for other applications to install: a plugin of panels of any user type, with the service provider that discovers its section, and the steps that install it in the application, which the command prints: `cargo add --path`, the provider in `src/app.rs` and `.plugin::<..>()` on the panel. Either way, the command also writes `tests/redirects_plugin.rs`, which runs [the boot's checks](#what-the-boot-checks) on the plugin.

## What the boot checks

A plugin is code that the application didn't write, so the panel checks it as it boots, and refuses to start, naming the plugin, when:

- the plugin was compiled against another `halogen::schema::VERSION` than the application's Halogen;
- two plugins share an ID;
- the plugin's config section isn't set;
- an embedded asset module's namespace isn't a plain name, such as `redirects`, is Halogen's own `halogen`, or names a file that the bundle doesn't have;
- one of its resources or pages takes a slug that another resource or page has;
- it renders a component, in a render hook, a custom field, column, entry or widget, or a custom page, that none of its asset modules lists;
- something it adds fails a check of its own, as the same resource or page of the application would.

`halogen::testing::assert_plugin_conforms::<User, Redirects>()` runs these checks in a test, and also checks that the schema of each of the plugin's resources and render hooks reads back as the types that the renderer is generated from (see [Testing](testing.md#the-boot-check)). The schema's version, and what it promises a plugin across releases, is in [Version support](version-support.md#the-schema).
