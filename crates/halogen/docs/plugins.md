# Plugins and custom components

- [Introduction](#introduction)
- [Asset modules](#asset-modules)
- [Custom fields, columns and entries](#custom-fields-columns-and-entries)
- [Custom pages](#custom-pages)
- [Render hooks](#render-hooks)
- [Writing a plugin](#writing-a-plugin)
- [What the boot checks](#what-the-boot-checks)

## Introduction

The React bundle inside the `halogen` crate draws every field, column, entry, widget and page that Halogen has, so a panel that sticks to them needs no Node. When the panel needs something Halogen doesn't draw, such as a map or a calendar, the application writes that piece in React. Each piece has two halves:

- a Rust type that names the component and types what it receives, a struct that ts-rs exports to TypeScript;
- a React component in the application's asset module, an ES module that the panel loads beside its own bundle, typed by that export.

The server and the component read one type, so a prop renamed in Rust fails the component's type check instead of a page in production.

Four kinds of piece take a component: a [custom field, column, entry or widget](#custom-fields-columns-and-entries), a [custom page](#custom-pages), and a component in one of the layout's [render hooks](#render-hooks). A [plugin](#writing-a-plugin) bundles resources, pages, navigation items, render hooks and asset modules under one ID, for one application or for many, and the panel [checks it](#what-the-boot-checks) as it boots.

All of this comes with the crate's `custom-components` feature, which also brings `halogen::TS` and is on by default (see [Cargo features](installation.md#cargo-features)).

## Asset modules

An asset module registers the application's components with the panel, by the names that their Rust types give them. `@halogenhq/react/registry` has a function for each kind:

- `registerHalogenComponent` registers the component of a custom field, column, entry or widget, or of a render hook;
- `registerHalogenPage` registers the loader of a custom page's component;
- `registerHalogenIcon` registers an icon that `Icon::custom` names (see [Icons](panel.md#icons)).

```js
import { lazy } from 'react';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';

registerHalogenComponent('MapPicker', lazy(() => import('./halogen/map-picker.js')));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
```

Each component sits behind `lazy` and a dynamic `import()`, so the browser fetches it the first time a page shows it, and the module that the panel loads up front holds little more than these calls. A name registered twice throws, and so does a component under the name of one of Halogen's own, or a page in Halogen's `Halogen/` namespace.

`Panel::asset_module("/build/halogen-extensions.js")` adds the module, which the panel imports before it renders the first page of its layout. The Forge's module registers its map picker, the venue's map column and entry, the dashboard's next-meetup widget, the Calendar page and the anvil of its logo.

### Building the module

The page's import map resolves `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@halogenhq/react/registry` to the panel's own copies. A module built with those left external shares the panel's React, its Inertia router, its form state, its registry and its UI primitives, instead of running copies beside them. It leaves `@ui-sdk` external as well, for the reason that [What a component builds with](#what-a-component-builds-with) gives.

An application with a frontend build writes the module in TypeScript, typed by the `.gen.ts` files that `cargo test` exports, and builds it with Vite's library mode:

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

The panel asks for the module by its URL, so build it under a fixed name; the chunks it imports may carry hashes in their names, as Vite gives them, or not. The Forge has no JavaScript build: it writes its module and components by hand, as plain ES modules in `public/build`.

### Loading and deploys

The module is a file of the application's `public` directory, and the panel refuses to boot when the file isn't there. Halogen's own script, which carries the request's nonce, imports it, and the strict [Content Security Policy](security.md#content-security-policy) trusts what a trusted script loads through `'strict-dynamic'`, so the module needs no source of its own in the policy.

The page loads the module at a URL that carries its version, as `/build/halogen-extensions.js?id=…`. The version is a hash of the module, of every file it imports by a relative path, such as `./halogen/calendar.js`, and of whatever those import in turn. The panel reads these files once, or on every request while `APP_DEBUG` is on, and its import map points each imported file at its own content hash too. The modules' versions join the hashes of Halogen's bundle, its fonts and the page's stylesheet in the panel's Inertia version. A deploy that changes the module, or any one file behind it, therefore reloads the pages that browsers hold open, and no page runs a stale file.

### What a component builds with

A component imports what the panel's own pages use from `@halogenhq/react`:

- the panel's UI primitives, such as `Button`, `Card`, `Badge`, `Dialog` and `Popover`, so that the component matches the panel in light and dark mode and in its accent (see [UI primitives](panel.md#ui-primitives));
- the formatter of the panel's columns and entries. `formatDate('dateTime', meetup.startsAt, { timeZone: useTimeZone() })` returns a moment's `text` in the viewer's language and the [panel's time zone](panel.md#time-zones), its `machine` form for `<time dateTime>` and its `full` form for a tooltip, and `formatNumber(fee, { currency: 'VND' })` writes an amount as money;
- the translator and the panel's hooks;
- the types of what each kind of component receives, `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`, `CustomWidgetProps`, `CustomPageProps` and `RenderHookProps`, each generic over the props that ts-rs exports.

The primitives run on UI SDK, whose core keeps the page's one stack of open layers: it decides which popup Escape or a click outside closes, where the focus returns, and whose shortcuts run. A component's popover built from `@halogenhq/react`'s `Popover` joins that stack, so inside one of the panel's dialogs, Escape closes the popover and leaves the dialog open, and the focus returns inside the dialog. Popups open in the browser's top layer, so a component's container never clips them.

A component never imports `@ui-sdk/react` or `@ui-sdk/core` itself. The import map has no entry for UI SDK, so such an import would bundle a second copy of its core into the module, while UI SDK asks for one copy per page, and it would tie the module to a UI SDK beta that the panel leaves behind when Halogen upgrades. With `@ui-sdk` left external, as in the configuration above, such an import fails as the module loads, before any of it runs. A component that needs a UI SDK primitive that `@halogenhq/react` doesn't export is a request for Halogen to export it.

The components' Tailwind utilities compile into the panel's [custom theme](panel.md#custom-theme), together with Halogen's stylesheet and against its tokens, and the panel loads the theme in place of its own stylesheet.

### Generating the pieces

`laravel make:halogen-component MapPicker` writes a custom field's type in `src/admin/components/map_picker.rs`, its React component in `resources/js/halogen/components/map-picker.tsx`, and its registration in `resources/js/halogen-extensions.ts`; `--column` and `--entry` write a column or an entry instead. `laravel make:halogen-page Calendar --react` writes a custom page in `src/admin/pages/calendar.rs`, adds it to the panel, and writes its component in `resources/js/halogen/pages/calendar.tsx`. When the asset module doesn't exist yet, either command creates it and prints the Vite configuration above and the `asset_module` call that loads it.

## Custom fields, columns and entries

A custom field is a form field whose control is a component of the asset module. Its type implements `CustomField`, with the name the module registers the component under and the type of the props it receives, which derives ts-rs's `TS` through `halogen::TS`. The Forge's venues pick their place on a map:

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

`MapPicker::new(Venue::location, MapPickerProps { center: [21.0285, 105.8542], zoom: 12 })` builds the field, which takes `label`, `required`, conditions and every other option of a field. Only the control is the application's. The server still validates the field with its rules, evaluates its conditions and visibility, and decodes its value into the column's type before it writes.

The component receives the field's schema as `component`, with the props as `component.props`, and the field's current `value`; it calls `onChange` with the JSON that the column decodes from. The panel draws the label, the helper text and the error around it, and hands the component what makes it a labelled control: the `id` that the label names, `ariaDescribedBy`, `error` and `disabled`.

A table's cells and a View page's entries take components the same way, through `CustomColumn` and `CustomEntry`. The Forge's venues list links each venue's coordinates to the map, and a venue's View page shows the place on a static map:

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

A cell's component receives its column's schema as `column`, with the props as `column.props`, the cell's `value` and its `record`. An entry's component receives its schema as `component`, with the props as `component.props`, and the record's `value`.

A widget takes a component when its content implements `CustomWidget`, a serializable struct that derives `TS` and names its `COMPONENT`. The component receives the struct as `data` (see [Widgets](panel.md#widgets)). The Forge's dashboard shows the next meetup and its venue's map this way.

## Custom pages

Some pages are no form or table at all, such as The Forge's calendar of the month's published posts and meetups. A custom page hands its whole content to a component of the asset module, which renders inside the panel's layout. Its type implements `CustomPage`:

- constants name its component, its slug and its title, and place it in the sidebar;
- `authorize` decides who may open it;
- `props` computes what its component receives, a struct that ts-rs exports.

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

`.custom_page::<CalendarPage>()` adds the page to the panel, which serves it at `{panel}/{SLUG}`. `props` runs on every visit, for the user who opens the page, so the calendar goes through `PostResource::query` and shows only the posts that the user reaches on the posts list.

The page's sidebar item takes its icon, and its place in a [navigation group](panel.md#navigation) such as The Forge's `Desk::Newsroom`, from the constants. `NAVIGATION_LABEL`, `NAVIGATION_SORT` and `SHOULD_REGISTER_NAVIGATION` set its label, its order and whether it has an item at all, as a schema page's arguments do. `navigation_badge(user)` returns a badge that loads after the page; The Forge's calendar counts the meetups of the coming week. A user whom `authorize` refuses sees no item, and gets a `403` with the refusal's message on opening the URL.

The layout shows the `TITLE` as the heading, and the component below it, which receives the `props` and the page's `title`. The content is as wide as `MAX_CONTENT_WIDTH` allows, or as the panel's [content width](panel.md#layout) when it is unset; The Forge's month grid takes the full window. Like Halogen's own pages, the component may hand the layout its breadcrumbs and header actions through a `layout` property. Moving to or from the page swaps only the content, and the sidebar stays mounted. A page whose component is named in Halogen's `Halogen/` namespace fails the boot.

## Render hooks

Some components belong to no field or page, but to the layout around every page, such as a support chat or a link to single sign-on. A render hook places a component of an asset module at one of the layout's fixed places, with typed props:

| Hook | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`, for `<meta>`, `<link>` and `<title>`. |
| `BodyEnd` | At the end of the document's body, such as a support chat. |
| `LoginFormBefore`, `LoginFormAfter` | Above and below the login form, such as a link to single sign-on. |
| `SidebarNavStart`, `SidebarNavEnd` | At the start and the end of the sidebar's navigation. |
| `ContentBefore`, `ContentAfter` | Above each page's heading, and below its content. |
| `UserMenuBefore`, `UserMenuAfter` | Above and below the user menu. |

The component's type implements `HookComponent`, which names its `COMPONENT` and its `Props`, and the component receives the props as `props`. `Panel::render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, props)` adds it after whatever the hook already renders. The document's hooks and the login form's render for guests too, which makes their props public; the others reach only the users whom the panel lets in. The Redirects plugin in [Writing a plugin](#writing-a-plugin) puts a notice at the end of the sidebar's navigation.

## Writing a plugin

A plugin is a type that implements `Default` and `Plugin<User>`, which declares:

- `ID`, which no other plugin of the panel may share;
- `SCHEMA`, the schema version it was built for: `halogen::schema::VERSION` as its own crate compiled it;
- `Config`, the section of the application's configuration that holds its settings;
- `register`, which hands the panel what the plugin brings, through the panel's own builder methods.

The panel builds the plugin with `Default`, so a plugin has no fields to set in code: its settings live in its config section, which each deploy sets.

The Forge's Redirects plugin keeps the old links of renamed posts working. A post's slug follows its headline, so without the plugin a better headline would break every link that readers and search engines hold to the post. The plugin brings the redirects' resource, a page that checks where a reader's link leads, a link to Search Console for editors, and a notice in the sidebar:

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
    /// The website's Search Console property.
    #[env("REDIRECTS_SEARCH_CONSOLE_PROPERTY", default = "https://theforge.example/")]
    pub search_console_property: String,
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

/// The plugin's built bundle, which the binary carries.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/redirects/dist");

#[derive(Default)]
pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = RedirectsConfig;

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        let property = config.search_console_property.clone();
        panel
            .resource::<RedirectResource>()
            .page::<CheckLinkPage>()
            .navigation_item(
                NavigationItem::new("Search Console")
                    .url_using(move |_| {
                        Ok(format!("https://search.google.com/search-console/index?resource_id={property}"))
                    })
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
# fn main() {}
```

`Panel::new(..).plugin::<Redirects>()` installs the plugin. The panel registers its plugins in the order they were added, once the application's configuration is final, and hands each `register` its section; a plugin may add another plugin, which registers after it.

### Configuration

The section is a struct that derives `laravel::config::Section`, whose fields read the environment, as `REDIRECTS_POST_PATH` does. The application discovers the sections of the plugins in its own crate together with its own. A plugin crate discovers its section in its service provider's `config`, with `config.discover(env!("CARGO_CRATE_NAME"), env)`, and the application adds that provider. A panel whose plugin's section isn't set refuses to boot.

### The plugin's bundle

A plugin carries its asset module inside its binary, so the application copies nothing into `public`. `laravel::embed!` embeds the directory of the built bundle, and `AssetModule::embedded("redirects", BUNDLE, "redirects.js")` serves it at `/vendor/redirects/`, as a package's assets are served. The module imports its chunks by relative paths, and the import map loads the module and each chunk at the embedded file's content hash, which joins the panel's Inertia version as an application's module does.

The bundle is built as an application's module is: with the same modules left external, UI SDK among them, and with components that build on `@halogenhq/react`. `.components([..])` and `.pages([..])` list what the module registers, so the boot can check that every component the plugin renders has a module behind it.

### Write events

Beyond the panel's builder, a plugin may listen to the panel's [write events](resources.md#transactions-and-write-events), which every resource's writes dispatch. The Redirects plugin listens to `RecordUpdated` with an `at_dispatch` listener, which records a renamed post's old link inside the transaction of the save that renamed it, so the rename and its redirect commit or roll back together.

### Starting a plugin

`laravel make:halogen-plugin Redirects` starts a plugin inside the application, in `src/admin/plugins/redirects.rs`, with an empty config section, and adds it to the panel. With `--crate`, it starts a plugin crate under `packages/` instead, for other applications to install: a plugin of panels of any user type, with the service provider that discovers its section. The command then prints the steps that install the crate in the application: `cargo add --path`, its provider in `src/app.rs`, and `.plugin::<..>()` on the panel. Either way, it also writes `tests/redirects_plugin.rs`, which runs [the boot's checks](#what-the-boot-checks) on the plugin.

## What the boot checks

A plugin is code that the application didn't write, so the panel checks it as it boots. It refuses to start, with a problem that names the plugin, when:

- its `SCHEMA` differs from the `halogen::schema::VERSION` of the application's Halogen;
- another plugin has its ID, or the panel adds it twice;
- the application hasn't set its config section;
- an embedded asset module's namespace is Halogen's own `halogen` or isn't a plain name such as `redirects`, or the bundle lacks the module's file;
- a slug of one of its resources or pages is already another resource's or page's;
- a render hook, a custom field, column, entry or widget, or a custom page of the plugin names a component that none of its asset modules lists;
- anything it adds fails its own check, as it would in the application's code.

`halogen::testing::assert_plugin_conforms::<User, Redirects>()` runs these checks in a test. It also checks that the schema of each of the plugin's resources and render hooks reads back as the types that the renderer is generated from (see [Testing](testing.md#the-boot-check)). [Version support](version-support.md#the-schema) describes the schema's version and what it promises a plugin from one release to the next.
