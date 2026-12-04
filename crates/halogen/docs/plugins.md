# Plugins and custom components

- [Introduction](#introduction)
- [Asset modules](#asset-modules)
- [Custom fields, columns and entries](#custom-fields-columns-and-entries)
- [Custom pages](#custom-pages)
- [Render hooks](#render-hooks)
- [Writing a plugin](#writing-a-plugin)
- [What the boot checks](#what-the-boot-checks)

## Introduction

Halogen renders its built-in fields, columns, entries, widgets and pages with the React bundle inside the crate, so an application needs no Node for them. When the panel needs a component that Halogen doesn't have, such as a map, the application writes it in React, in an ES module of its own that the panel loads, and types its props with a Rust struct that ts-rs exports to TypeScript, so that the server and the component read the same type. A plugin packages resources, pages, navigation items, render hooks and asset modules under an ID, for one application or for many.

## Asset modules

`Panel::asset_module("/build/halogen-extensions.js")` loads your ES module before the first page of the panel's layout. The module registers the components of your custom fields, columns, entries and widgets with `registerHalogenComponent`, and the pages of your custom pages with `registerHalogenPage`:

```js
import { lazy } from 'react';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';

registerHalogenComponent('MapPicker', lazy(() => import('./halogen/map-picker.js')));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
```

The page maps `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@halogenhq/react/registry` to the panel's own copies with an import map, so build your module with those left external: your components then share the panel's React, Inertia router and form state. `@halogenhq/react` also exports the panel's formatter, so a component shows a date or an amount as the panel's columns and entries do: `formatDate('dateTime', meetup.startsAt)` returns its text in the viewer's language and zone, its `machine` form for `<time dateTime>` and its `full` form for a tooltip, and `formatNumber(fee, { currency: 'VND' })` its money. The panel's strict Content Security Policy lets the module run through `'strict-dynamic'`, so it needs no source of its own. The Forge's module is written by hand as a plain ES module, so that it runs without Node; an application with a build writes it in TypeScript, typed by the `.gen.ts` files that `cargo test` exports.

The module is a file of your `public` directory, and the panel fails to boot when it isn't there. The page loads it at its version, `/build/halogen-extensions.js?id=…`: a hash of the module and of every file it imports by a relative path, such as `import('./halogen/calendar.js')`, and of those that they import in turn, which the panel reads once, or on each request with `APP_DEBUG`. The page's import map loads each of those files at its own content hash, and every module's version, with the hashes of Halogen's own bundle, makes the panel's Inertia version. A deploy that changes the module, or only a file it imports, therefore reloads the pages that browsers have open, and they never run a stale file. Build the module under a fixed name, since the panel names its URL; its chunks may carry hashes in their names, as Vite's do, or not.

`laravel make:halogen-component MapPicker` writes a custom field in `src/admin/components/map_picker.rs`, its React component, and its registration in the asset module; `--column` and `--entry` make a column or an entry instead. `laravel make:halogen-page Calendar --react` writes a custom page.

## Custom fields, columns and entries

A custom field is a form field whose control is a component of your asset module. It implements `CustomField` with the component's name and the type of its props, which derives ts-rs's `TS` through `halogen::TS`. The Forge's venues pick their place on a map:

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

`MapPicker::new(Venue::location, MapPickerProps { center: [21.0285, 105.8542], zoom: 12 })` is then a field like any other, with `label`, `required`, conditions and the rest. The field validates and writes as a built-in does: its rules, conditions and visibility are the server's, and its value decodes into the column's type. The component receives the field's props, with yours as `component.props`, and the field's `value`, which it writes back with `onChange` as the JSON that the column decodes from; `id`, `ariaDescribedBy`, `error` and `disabled` let it behave as a labelled control.

`CustomColumn` and `CustomEntry` do the same for a table's cell and a View page's entry, as The Forge shows a venue's coordinates as a link to the map in its list and as a static map on its page:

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

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = "name")]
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

A widget whose content implements `CustomWidget`, with a `COMPONENT`, renders through your module the same way, receiving its content as `data`; The Forge's dashboard shows the next meetup on its venue's map.

## Custom pages

A custom page is a page of the panel that a component of your asset module renders inside the panel's layout, for what no form can express, such as The Forge's calendar of the month's published posts and meetups. It implements `CustomPage`, whose `props` compute what the component receives, typed by a struct that ts-rs exports, and the panel adds it with `.custom_page::<CalendarPage>()`:

```rust
# use app::*;
use std::future::Future;

use halogen::custom::CustomPage;
use halogen::{HasLabel, Icon};
use laravel::auth::{Ability, Access};
use laravel::time::{Dates, Timestamp, ToSpan, civil, today};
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

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The posts are those the user reaches on the posts list, so a writer sees only their own.
    async fn props(user: &User) -> laravel::Result<CalendarProps> {
        let first = today().first_of_month();
        let start = |day: civil::Date| -> laravel::Result<Timestamp> {
            Ok(day.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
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

A user whom `authorize` denies neither sees the page's sidebar item nor may open it, which is a `403` with the denial's message. The page's component receives `props`, and the layout shows its `TITLE`. A component name in Halogen's own `Halogen/` namespace fails the boot.

## Render hooks

A render hook renders a component of an asset module at a fixed place of the panel's layout, on every page, with typed props:

| Hook | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`, for `<meta>`, `<link>` and `<title>`. |
| `BodyEnd` | At the end of the document's body, such as a support chat. |
| `LoginFormBefore`, `LoginFormAfter` | Above and below the login form, such as a link to single sign-on. |
| `SidebarNavStart`, `SidebarNavEnd` | At the start and the end of the sidebar's navigation. |
| `ContentBefore`, `ContentAfter` | Above each page's heading, and below its content. |
| `UserMenuBefore`, `UserMenuAfter` | Above and below the user menu. |

The component implements `HookComponent`, and `Panel::render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, props)` renders it after the components that the hook already renders. The hooks of the document and of the login form render for guests too, so their props are public; the others reach only the users that the panel lets in.

## Writing a plugin

A plugin implements `Plugin<User>`: its `ID`, unique among the panel's plugins, the `SCHEMA` version it was built for, its `Config` section, and `register`, which adds what it brings to the panel with the panel's own builder methods. The Forge's Redirects plugin keeps the old links of renamed posts: a post's slug follows its headline, so a better headline would otherwise break every link to the post.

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

pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = RedirectsConfig;

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        panel
            .resource(RedirectResource::new())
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

The host adds it with `Panel::new(..).plugin(Redirects)`. The panel registers its plugins as it registers itself, once the application's configuration is final, so each one receives its section: a section derives `laravel::config::Section`, and its fields read the environment, as `REDIRECTS_POST_PATH`. A plugin in the application's crate has its section discovered with the application's; a plugin crate discovers its own from its service provider's `config`, with `config.discover(env!("CARGO_CRATE_NAME"), env)`. A plugin may listen to the panel's [write events](resources.md#transactions-and-write-events), which carry every resource's writes, as the Redirects plugin keeps a renamed post's old link in the save's transaction.

A plugin ships its module inside its code: `AssetModule::embedded("redirects", BUNDLE, "redirects.js")` takes the directory that `laravel::embed!` embeds, which the panel serves at `/vendor/redirects/`, as a package's assets, so the host copies nothing into `public`. The module imports its chunks by relative paths, and loads at the embedded file's content hash, as does each chunk, through the import map; the hash of the module and its chunks joins the panel's Inertia version. `.components([..]).pages([..])` lists what a plugin's module registers, which the boot checks against what the plugin renders. The boot also fails when the namespace isn't a plain name of the plugin's own, or the bundle has no such file.

## What the boot checks

The panel's boot fails, naming the plugin, when:

- the plugin was built for another `halogen::schema::VERSION`;
- another plugin has its ID;
- its config section isn't set;
- a slug of its resources or pages is another resource's or page's;
- it renders a component, in a render hook, a custom field, column, entry or widget, or a custom page, that none of its asset modules lists;
- anything it adds has a problem of its own, as a resource of the application would.

`halogen::testing::assert_plugin_conforms(Redirects)` checks one plugin on its own, in a panel of its own: that it was built for this Halogen's schema version, that it boots with every component it renders listed, and that its resources' and render hooks' schema reads back as the schema types that the renderer is generated from (see [Testing](testing.md#the-boot-check)). The schema's version, and what it promises a plugin across releases, is in [Version support](version-support.md#the-schema).
