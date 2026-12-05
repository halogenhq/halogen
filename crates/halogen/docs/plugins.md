# Plugins and custom components

- [Introduction](#introduction)
- [Asset modules](#asset-modules)
- [Custom fields, columns and entries](#custom-fields-columns-and-entries)
- [Custom pages](#custom-pages)
- [Render hooks](#render-hooks)
- [Writing a plugin](#writing-a-plugin)
- [What the boot checks](#what-the-boot-checks)

## Introduction

Halogen renders its built-in fields, columns, entries, widgets and pages with the React bundle inside the crate, so an application needs no Node for them. When the panel needs a component that Halogen doesn't have, such as a map, the application writes it in React, in an ES module of its own that the panel loads. A Rust struct types the component's props and ts-rs exports it to TypeScript, so the server and the component read the same type. Custom components and `halogen::TS` come with the crate's `custom-components` feature, which is on by default (see [Cargo features](installation.md#cargo-features)). A plugin packages resources, pages, navigation items, render hooks and asset modules under an ID, for one application or for many.

## Asset modules

`Panel::asset_module("/build/halogen-extensions.js")` loads your ES module before the first page of the panel's layout. The module registers the components of your custom fields, columns, entries, widgets and render hooks with `registerHalogenComponent`, the components of your custom pages with `registerHalogenPage`, and the icons that `Icon::custom` names with `registerHalogenIcon` (see [Icons](panel.md#icons)):

```js
import { lazy } from 'react';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';

registerHalogenComponent('MapPicker', lazy(() => import('./halogen/map-picker.js')));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
```

The page maps `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@halogenhq/react/registry` to the panel's own copies with an import map, so build your module with those left external: its components then share the panel's React, Inertia router and form state. The panel's strict Content Security Policy lets the module run through `'strict-dynamic'`, so it needs no source of its own. An application with a frontend build writes the module in TypeScript, typed by the `.gen.ts` files that `cargo test` exports; The Forge writes its module by hand as a plain ES module, so it runs without a JavaScript build.

`@halogenhq/react` also exports the panel's UI primitives, such as `Button`, `Card` and `Badge`, and its formatter, so a component looks like the panel's own and shows a date or an amount as the panel's columns and entries do. `formatDate('dateTime', meetup.startsAt, { timeZone: useTimeZone() })` returns the moment's `text` in the viewer's language and the [panel's time zone](panel.md#time-zones), its `machine` form for `<time dateTime>` and its `full` form for a tooltip; `formatNumber(fee, { currency: 'VND' })` returns the amount as money. The Tailwind utilities that your components use compile into a [custom theme](panel.md#custom-theme), together with Halogen's stylesheet and against the panel's tokens, which the panel loads in place of its own stylesheet.

The module is a file of your `public` directory, and the panel refuses to start when the file isn't there. The page loads it at its version, as `/build/halogen-extensions.js?id=…`: a hash of the module, of every file it imports by a relative path, such as `./halogen/calendar.js`, and of the files that those import in turn. The panel reads them once, or on each request while `APP_DEBUG` is on. The import map loads each imported file at its own content hash, and the versions of every module, with the hashes of Halogen's bundle and of the page's stylesheet, make the panel's Inertia version. A deploy that changes the module, or only a file it imports, therefore reloads the pages that browsers have open, which never run a stale file. Build the module under a fixed name, since the panel names its URL; its chunks may carry hashes in their names, as Vite's do, or not.

`laravel make:halogen-component MapPicker` writes a custom field in `src/admin/components/map_picker.rs`, its React component in `resources/js/halogen/components/map-picker.tsx`, and its registration in the asset module; `--column` and `--entry` make a column or an entry instead. `laravel make:halogen-page Calendar --react` writes a custom page.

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

`MapPicker::new(Venue::location, MapPickerProps { center: [21.0285, 105.8542], zoom: 12 })` is then a field like any other, with `label`, `required`, conditions and the rest. It validates and writes as a built-in field does: its rules, conditions and visibility are the server's, and its value decodes into the column's type. The component receives the field's props, with yours as `component.props`, and the field's `value`, which it writes back with `onChange` as the JSON that the column decodes from; `id`, `ariaDescribedBy`, `error` and `disabled` let it behave as a labelled control.

`CustomColumn` and `CustomEntry` do the same for a table's cell and a View page's entry. The Forge shows a venue's coordinates as a link to the map in its list, and as a static map on its page:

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

A cell's component receives the cell's value and record, and an entry's the record's value, each with your props as `column.props` or `component.props`. A [widget](panel.md#widgets) whose content implements `CustomWidget`, with a `COMPONENT`, renders through your module the same way and receives its content as `data`: The Forge's dashboard shows the next meetup on its venue's map.

## Custom pages

A custom page is a page of the panel that a component of your asset module renders inside the panel's layout, for what no form can express, such as The Forge's calendar of the month's published posts and meetups. It implements `CustomPage`, whose `props` compute what the component receives, typed by a struct that ts-rs exports, and the panel adds it with `.custom_page::<CalendarPage>()`:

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

The page is at `{panel}/{SLUG}` and joins the sidebar's group of The Forge's `Desk::Newsroom`, a [navigation group](panel.md#navigation) typed as an enum. `NAVIGATION_LABEL`, `NAVIGATION_SORT` and `SHOULD_REGISTER_NAVIGATION` place its sidebar item as a schema page's arguments do, and `navigation_badge(user)` gives the item a badge that loads after the page, as The Forge's calendar counts the week's meetups. A user whom `authorize` denies doesn't see the item, and opening the page is a `403` with the denial's message.

The component receives `props` beside the page's `title`, and the layout shows the `TITLE` as the heading, in content as wide as `MAX_CONTENT_WIDTH` sets, or else the panel's [content width](panel.md#layout): a month grid reads better the wider it is, so The Forge's calendar fills the window. A visit to the page swaps only the content, so the sidebar stays mounted, as between Halogen's own pages. A component name in Halogen's own `Halogen/` namespace fails the boot.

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

The component's type implements `HookComponent`, with its `COMPONENT` and the type of its `Props`, and `Panel::render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, props)` renders it after the components that the hook already renders. The hooks of the document and of the login form render for guests too, so their props are public; the others reach only the users whom the panel lets in. [Writing a plugin](#writing-a-plugin) shows one.

## Writing a plugin

A plugin is a type that implements `Default` and `Plugin<User>`: its `ID`, unique among the panel's plugins, the `SCHEMA` version it was built for, its `Config` section, and `register`, which adds what the plugin brings with the panel's own builder methods. The panel builds the plugin with `Default`, so its settings come from its section, which the deploy sets, rather than from fields set in code. The Forge's Redirects plugin keeps the old links of renamed posts: a post's slug follows its headline, so a better headline would otherwise break every link to the post.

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

The host adds it with `Panel::new(..).plugin::<Redirects>()`. The panel registers its plugins as it registers itself, once the application's configuration is final, so each plugin receives its section. A section derives `laravel::config::Section`, and its fields read the environment, as `REDIRECTS_POST_PATH`. A plugin in the application's crate has its section discovered with the application's; a plugin crate discovers its own from its service provider's `config`, with `config.discover(env!("CARGO_CRATE_NAME"), env)`, and the host adds that provider.

A plugin ships its module inside its code. `AssetModule::embedded("redirects", BUNDLE, "redirects.js")` takes the directory that `laravel::embed!` embeds, which the panel serves at `/vendor/redirects/` as a package's assets, so the host copies nothing into `public`. The module imports its chunks by relative paths, and the import map loads the module and each chunk at the embedded file's content hash, which joins the panel's Inertia version. `.components([..]).pages([..])` lists what the module registers, which the boot checks against what the plugin renders. A plugin may also listen to the panel's [write events](resources.md#transactions-and-write-events), which carry every resource's writes: the Redirects plugin keeps a renamed post's old link inside the save's transaction.

`laravel make:halogen-plugin Redirects` writes a plugin of the application in `src/admin/plugins/redirects.rs`, with an empty config section, and adds it to the panel. With `--crate`, it writes a plugin crate under `packages/` instead, with the service provider that discovers its section and a plugin of panels of any user type, and prints the steps that add it to the application: `cargo add --path`, the provider in `src/app.rs` and `.plugin::<..>()` on the panel. Both write `tests/redirects_plugin.rs`, which runs [the boot's checks](#what-the-boot-checks) on the plugin.

## What the boot checks

The panel's boot fails, naming the plugin, when:

- the plugin was built for another `halogen::schema::VERSION`;
- another plugin has its ID;
- its config section isn't set;
- an embedded asset module's namespace isn't a plain name of its own, such as `redirects`, or its bundle has no such file;
- a slug of its resources or pages is another resource's or page's;
- it renders a component, in a render hook, a custom field, column, entry or widget, or a custom page, that none of its asset modules lists;
- anything it adds has a problem of its own, as a resource of the application would.

`halogen::testing::assert_plugin_conforms::<User, Redirects>()` runs these checks in a test (see [Testing](testing.md#the-boot-check)). The schema's version, and what it promises a plugin across releases, is in [Version support](version-support.md#the-schema).
