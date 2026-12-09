# Plugins and custom components

- [Introduction](#introduction)
- [Asset modules](#asset-modules)
- [Custom fields, columns and entries](#custom-fields-columns-and-entries)
- [Custom pages](#custom-pages)
- [Render hooks](#render-hooks)
- [Custom elements](#custom-elements)
- [React components](#react-components)
- [Generating the pieces](#generating-the-pieces)
- [Writing a plugin](#writing-a-plugin)
- [What the boot checks](#what-the-boot-checks)

## Introduction

The panel's [renderer](renderers.md) draws every field, column, entry, widget and page that Halogen offers, so a panel built from them alone needs no Node. When the panel needs a piece that Halogen doesn't draw, such as a map or a calendar, the application provides it in two halves:

- a Rust type that names the component and types what it receives, as a struct that ts-rs exports to TypeScript;
- the component itself, in one of the application's asset modules, the ES modules that the panel loads beside its renderer's bundle.

Both halves read the same type, so renaming a prop in Rust breaks the component's type check rather than a page in production.

Nothing in the Rust half names a UI framework. The component is one of two kinds:

- one of the renderer's own components, written in its framework, as a React component is for `halogen-react`;
- a [custom element](#custom-elements): the platform's standard way to define a component, written with any framework or none, which every renderer hosts.

Which of the two it is depends only on the asset module that registers it. A component can switch between them with no change in Rust, and a plugin whose components are custom elements runs whatever renderer draws the panel.

A component can fill four kinds of piece: a [custom field, column, entry or widget](#custom-fields-columns-and-entries), a [custom page](#custom-pages), or a place in one of the layout's [render hooks](#render-hooks). A [plugin](#writing-a-plugin) gathers resources, pages, navigation items, render hooks, asset modules with their stylesheets, and routes under one ID, for one panel of one application or for any panel of any application, and the panel [checks it](#what-the-boot-checks) when it boots.

All of this needs the crate's `custom-components` feature, which is on by default and also provides `halogen::TS` (see [Cargo features](installation.md#cargo-features)).

## Asset modules

An asset module tells the panel which component draws each name that a Rust type gives. It does so through the functions of `@halogenhq/core/registry`:

- `registerHalogenComponent(name, load)` registers the loader of a renderer's component for a custom field, column, entry or widget, or for a render hook.
- `registerHalogenPage(name, load)` registers the loader of a renderer's component for a custom page.
- `registerHalogenElement(name, tag, load)` registers a component or a page written as the custom element `tag`, with the loader of the module that defines the element.
- `registerHalogenIcon(name, iconNode)` registers the icon that `Icon::custom` names, as a lucide icon node (see [Icons](panel.md#icons)).
- `registerHalogenEditorExtensions(name, load)` registers the TipTap extensions of a rich editor's plugin (see [Plugins](fields.md#plugins)).

A loader is a function that imports the component's module, such as `() => import('./halogen/pages/calendar')`. The renderer calls it the first time a page shows the component, so each component downloads when it is first needed. The module that the panel loads up front holds little besides these calls, and imports nothing from a framework.

Each function throws on a name that is registered already. `registerHalogenComponent` also throws on a component named like one of Halogen's own, and `registerHalogenPage` on a page in Halogen's `Halogen/` namespace. `registerHalogenElement` throws on a tag without a hyphen, or with Halogen's own `halogen-` prefix.

The Forge's module, `resources/js/halogen-extensions.ts`, registers its map picker, the map column and entry of a venue, the dashboard's next meetup and the Calendar page:

```ts
import { registerHalogenComponent, registerHalogenIcon, registerHalogenPage } from '@halogenhq/core/registry';

const location = () => import('./halogen/components/location');

registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));
registerHalogenComponent('LocationColumn', () => location().then((module) => ({ default: module.LocationColumn })));
registerHalogenComponent('LocationEntry', () => location().then((module) => ({ default: module.LocationEntry })));
registerHalogenComponent('NextMeetup', () => import('./halogen/components/next-meetup'));
registerHalogenPage('Calendar', () => import('./halogen/pages/calendar'));
```

The same module registers the anvil from the magazine's logo, as [Icons](panel.md#icons) shows.

### Targets

`Panel::asset_module` adds a module, which the panel imports before it renders its layout's first page. A module's type says what its components are written for, its target:

- `AssetModule::new::<React>("/build/halogen-extensions.js")` targets the renderer `React`, so its components are React components. The Forge's module is of this kind.
- `AssetModule::new::<CustomElements>("/halogen/elements.js")` targets `halogen::CustomElements`, so its components are custom elements, and the panel loads it whatever renderer draws the panel.

A panel loads every custom-element module and the modules of its own renderer. An application's module written for another renderer fails the boot, since none of its components could render. A [plugin](#writing-a-plugin) may bring a module for each renderer it supports. The panel skips the plugin's modules for other renderers, and checks that the modules it does load cover everything that the plugin renders.

Each panel lists its own modules. An application with [several panels](panel.md#several-panels) adds the module to each panel that shows one of its components, and `.components([..])` and `.pages([..])` list, for that panel, what the module registers: The Forge's contributors' portal loads the same module as the staff's panel, listed with `.pages([CalendarPage::COMPONENT])`, since the Calendar is the one piece of it that the portal shows.

### Loading and deploys

An application's module is a file in its `public` directory, given by its path there, such as `/build/halogen-extensions.js`, without a query or a fragment. The panel won't boot while the file is missing. The renderer's script, which carries the request's nonce, imports the module. Under the strict [Content Security Policy](security.md#content-security-policy), `'strict-dynamic'` extends trust to what a trusted script loads, so the module needs no source in the policy, and a custom element's `customElements.define` needs no directive either.

The page loads the module at a URL that carries its version, such as `/build/halogen-extensions.js?id=…`. That version hashes the module together with every file it imports by a relative path, such as `./halogen/calendar.js`, and with whatever those files import in turn. The panel reads these files once, or on each request while `APP_DEBUG` is on, and its import map points each imported file at its own content hash as well. The modules' versions are part of the panel's Inertia version, beside the hashes of the renderer's bundle, its fonts and the page's stylesheet. A deploy that changes a module, or any file behind it, therefore reloads the pages that browsers have open, and no page keeps running an outdated file.

Through the page's [import map](renderers.md#the-import-map), a module shares the panel's own module instances: `@halogenhq/core`, `@halogenhq/core/registry`, `@inertiajs/core` and the renderer's own specifiers all resolve to the panel's bundle. That is how a module's registrations reach the panel's registry, and how its components run on the panel's Inertia router.

### When a module is missing

A module that fails to load, such as one that a deploy left out, is reported in the browser's console, and the rest of the panel keeps working. A custom page in that state shows the panel's error page, inside the panel's layout with the sidebar in place, whether no module registers its component or its module or its own code failed to load. The page names the page and the module: "Calendar can't show, since the asset module /build/halogen-extensions.js failed to load." A field, column, entry or widget in the same state shows a notice in its place that says the same, and the page around it works.

## Custom fields, columns and entries

A custom field is a form field whose control is a component from an asset module. Its type implements `CustomField`. That trait gives the name that the module registers the component under, and the type of the props that the control receives, a struct that derives ts-rs's `TS` through `halogen::TS`. A venue of The Forge marks its place on a map:

```rust,standalone_crate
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

The field is built with `MapPicker::new(Venue::location, MapPickerProps { center: [21.0285, 105.8542], zoom: 12 })`. It takes `label`, `required`, conditions and every other option that a field has, and the application supplies only the control. The server still validates the field against its rules, evaluates its conditions and visibility, and decodes its value into the column's type before writing it.

The control receives the field's schema as `component`, with the props in `component.props`, and the field's current `value`. It writes back the JSON that the column decodes. The panel draws the label, the helper text and the error around the control. It passes the control what makes it a labelled control: the `id` that the label points to, the ids that describe it, `error` and `disabled`. `@halogenhq/core` types all of it as `CustomFieldProps<MapPickerProps>`. The value itself is typed only as far as the column's type allows: a JSON column such as the venue's `location` holds whatever the control writes, which the control checks as it reads it.

Table cells and the entries of a View page take components in the same way, through `CustomColumn` and `CustomEntry`. The Forge's list of venues links each venue's coordinates to the map, and a venue's View page shows its place on a static map:

```rust,standalone_crate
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

A cell's component receives the column's schema as `column`, with the props in `column.props`, the cell's `value` and its `record`, typed as `CustomColumnProps`. An entry's component receives the entry's schema as `component`, with the props in `component.props`, and the record's `value`, typed as `CustomEntryProps`.

A widget takes a component when its content implements `CustomWidget`: a serializable struct that derives `TS` and names its `COMPONENT`. The component receives the struct as `data`, typed as `CustomWidgetProps` (see [Widgets](panel.md#widgets)). The next meetup on The Forge's dashboard, with its venue's map and a link to its month on the Calendar, is such a widget.

## Custom pages

Some pages are neither a form nor a table, such as The Forge's calendar of the month's published posts and meetups. A custom page hands its content to a component from an asset module, which draws inside the panel's layout. The page's type implements `CustomPage`:

| Item | What it does |
|---|---|
| `COMPONENT`, `SLUG`, `TITLE` | The name that the module registers the component under, the page's path segment, and its heading and tab title. |
| `NAVIGATION_LABEL`, `NAVIGATION_ICON`, `NAVIGATION_GROUP`, `NAVIGATION_SORT`, `SHOULD_REGISTER_NAVIGATION` | Its item in the navigation, as a schema page's arguments set it. |
| `MAX_CONTENT_WIDTH` | How wide its content grows, or the panel's [content width](panel.md#layout) when unset. |
| `REQUIRES_TENANT_SUBSCRIPTION` | Whether the page needs the tenant's subscription, `Some(true)`, or stays open under a panel that [requires one](panel.md#billing), `Some(false)`. It follows the panel when unset. |
| `authorize(user)` | Who may open it. Required. |
| `Query` and `props(user, query)` | The parameters of its URL, and what the component receives for them, a struct that ts-rs exports. Required (see [Parameters and partial reloads](#parameters-and-partial-reloads)). |
| `navigation_badge(user)` | Its item's badge. |
| `handlers(handlers)` | Its typed [handlers](#handlers), the requests that its component sends. |
| `header_actions(actions)` | The [actions of its header](#header-actions). |
| `transaction(enabled, write)` | Runs its handlers' and its actions' writes in the panel's [transaction](#writes-in-a-transaction). |

The Forge's Calendar shows the month that its URL names, and lets the community team drag a meetup onto another day:

```rust,standalone_crate
# use app::*;
use std::future::Future;

use halogen::custom::{BoxFuture, CustomPage, PageHandler, PageHandlers};
use halogen::i18n::timezone;
use halogen::{HasLabel, Icon, Width};
use laravel::auth::{Ability, Access};
use laravel::http::Query;
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::models::{Meetup, MeetupPolicy, Post, User};
use crate::policies::AdminPolicy;

/// What the `Calendar` page component receives as `props`.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/calendar.gen.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarProps {
    /// The month shown, as `2026-12`, and the months around it, which the `month` parameter takes.
    pub month: String,
    pub previous_month: String,
    pub next_month: String,
    /// The titles of the month's published posts.
    pub posts: Vec<String>,
    /// Where a meetup that the user drops on another day moves, for those who organise meetups.
    pub move_url: Option<String>,
}

/// The calendar's parameters: the month that it shows, or else the current month.
#[laravel::query]
pub struct CalendarQuery {
    pub month: Option<String>,
}

pub struct CalendarPage;

impl CustomPage for CalendarPage {
    type User = User;
    type Props = CalendarProps;
    type Query = Query<CalendarQuery>;

    const COMPONENT: &'static str = "Calendar";
    const SLUG: &'static str = "calendar";
    const TITLE: &'static str = "Calendar";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Calendar);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = Some(&Desk::Events);
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The posts are those the user reaches on the posts list of the request's publication, so a
    /// writer sees only their own, and the month is one of the panel's time zone.
    async fn props(user: &User, Query(query): Query<CalendarQuery>) -> laravel::Result<CalendarProps> {
        let zone = timezone();
        let first = query
            .month
            .and_then(|month| civil::Date::strptime("%Y-%m-%d", format!("{month}-01")).ok())
            .unwrap_or_else(|| laravel::now().timestamp().to_zoned_datetime(zone.clone()).date().first_of_month());
        let start = |day: civil::Date| -> laravel::Result<Timestamp> {
            Ok(day.to_zoned_datetime(zone.clone())?.start_of_day()?.timestamp())
        };
        let (from, to) = (start(first)?, start(first.plus(1.month()))?);
        let posts = PostResource::scoped_query(user)?
            .filter(Post::published.eq(true))
            .filter(Post::published_at.ge(from) & Post::published_at.lt(to))
            .get()
            .await?;
        Ok(CalendarProps {
            month: first.format("%Y-%m"),
            previous_month: first.minus(1.month()).format("%Y-%m"),
            next_month: first.plus(1.month()).format("%Y-%m"),
            posts: posts.into_iter().map(|post| post.title).collect(),
            move_url: match user.role.can_moderate() {
                true => Some(MoveMeetup::url()?),
                false => None,
            },
        })
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<MoveMeetup>()
    }

    fn transaction<'a, T: Send + 'a>(enabled: bool, write: BoxFuture<'a, T>) -> BoxFuture<'a, T> {
        match enabled {
            true => Box::pin(laravel::db::transaction(async move |_| write.await)),
            false => write,
        }
    }
}

/// The meetup that an organiser drops on another day, and that day.
#[laravel::input]
#[validate(authenticated)]
#[derive(halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/calendar.gen.ts")]
pub struct MoveMeetupInput {
    #[validate(required)]
    #[ts(type = "number")]
    pub meetup: i64,
    /// The day, as `2026-12-10`.
    #[validate(required, date)]
    pub day: String,
}

/// What the calendar tells the organiser once the meetup moved.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/calendar.gen.ts")]
pub struct MovedMeetup {
    pub message: String,
}

/// Moves a meetup to the day that an organiser drops it on, at the same time of day.
pub struct MoveMeetup;

impl PageHandler<CalendarPage> for MoveMeetup {
    const NAME: &'static str = "move-meetup";
    type Input = MoveMeetupInput;
    type Output = MovedMeetup;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.role.can_moderate() {
            true => Access::allow(),
            false => Access::deny("The community team organises meetups."),
        })
    }

    async fn handle(user: &User, input: MoveMeetupInput) -> laravel::Result<MovedMeetup> {
        let mut meetup = Meetup::find(input.meetup).await?.ok_or_else(|| laravel::abort(404))?;
        MeetupPolicy::update(user, &meetup).authorize()?;
        let zoned = meetup.starts_at.to_zoned_datetime(timezone());
        let day = civil::Date::strptime("%Y-%m-%d", &input.day)?;
        let starts_at = zoned.with().date(day).build()?.timestamp();
        let title = meetup.title.clone();
        meetup.update().starts_at(starts_at).await?;
        Ok(MovedMeetup {
            message: format!("{title} moves to {}.", day.strftime("%A %-d %B")),
        })
    }
}
# fn main() {}
```

`.custom_page::<CalendarPage>()` adds the page to the panel, at `{panel}/{SLUG}`, or under the request's tenant in a panel with [tenants](panel.md#tenancy), as `/admin/forge/calendar`. `CalendarPage::url()` is its URL in the panel `Admin`, under the request's tenant, which a navigation item's `url_using` or a widget's link takes, as The Forge's next meetup links to its month with `format!("{}?month={month}", CalendarPage::url()?)`. `props` runs on each visit, for the user who opens the page. That is why the calendar reads its posts through `PostResource::scoped_query`: the posts of the request's publication that the same user reaches on the posts list, through the resource's tenant scope and its `query` hook.

The constants give the page's navigation item its icon and its [navigation group](panel.md#navigation), here The Forge's `Desk::Events`. `navigation_badge(user)` returns a badge that loads after the page. On The Forge's calendar, it counts the meetups of the coming week. A user whom `authorize` refuses sees no item, and opening the URL gives them a `403` with the refusal's message. A custom page joins no [cluster](panel.md#clusters).

The panel's layout draws the page's header, with the `TITLE` as its heading and the header actions beside it. Below that, the component draws the content. It receives the `props`, the page's `title`, the width of its content and the header actions, typed as `CustomPageProps<CalendarProps>`. The content is as wide as `MAX_CONTENT_WIDTH` allows, and The Forge's month grid spans the whole window. Moving to or from the page replaces only the content, and the sidebar stays mounted. A page whose component is named in Halogen's `Halogen/` namespace fails the boot.

### Parameters and partial reloads

`Query` is `()` for a page without parameters, or `laravel::http::Query<T>` of a `#[laravel::query]` struct, which the page's URL fills: `/admin/forge/calendar?month=2027-01` shows January. A field with a fallback, such as an `Option`, falls back to it when the query string leaves it out or holds what it can't read, so a stale bookmark still opens the page.

The page's `props` are an Inertia prop of their own, computed only when the response carries them. A visit that reloads only them runs `props` again with the new parameters, and leaves the rest of the page, its layout and its header as they are. Inertia's `<Link href="?month=2027-01" only={['props']}>` and `router.reload({ only: ['props'] })` make such visits, and the Calendar's links to the months around it work this way.

### Handlers

A handler is a typed request that the page's component sends beside the page's visits, such as the Calendar's move of a meetup. It implements `PageHandler<CalendarPage>`:

- `NAME`, in kebab case, places it at `POST {panel}/{SLUG}/{NAME}`, as `/admin/forge/calendar/move-meetup` under a tenant. `PageHandlers::add` panics on a name that isn't one kebab-case segment, on a second handler of the same name, and on `actions`, which the header's actions use.
- `Input` is a `#[laravel::input]` struct, which its rules validate. Invalid input answers `422` with the fields' errors.
- `Output` is what `handle` answers, as JSON. ts-rs exports both types for the component.
- `authorize` decides who may send it, after the page's own `authorize`, and a refusal answers `403` with its message. Without it, everyone who may open the page may send it.
- `handle` does the work.

Each panel that registers the page routes its handlers under the page's path in that panel, and a request for a name that the page lists no handler of answers `404`. `MoveMeetup::url()` is the handler's URL in the panel `Admin`, under the request's tenant, and `MoveMeetup::url_in::<Write>()` its URL in the panel `Write` (see [In several panels](#in-several-panels)). The page passes the URL to its component in its props, and only to the users who may send it. The component sends the input through Inertia's client, as `useHttp` does, so the request carries the session's XSRF token and waits its turn among the panel's own requests. It shows the answer with `toast()` from `@halogenhq/react`. In tests, `app.post("/admin/forge/calendar/move-meetup")` with the input as JSON sends it (see [Testing](testing.md#custom-pages)).

### Writes in a transaction

A custom page's writes need the database, which Halogen's crate leaves to the application, so `transaction` is the page's own. Its default runs the write as it is. The Forge's runs it in `laravel::db::transaction`, as above. The panel calls it for each handler and each header action, with `enabled` set from the [`database_transactions`](panel.md#writes) of the panel that serves the request.

### Header actions

A custom page's header takes the same typed [page actions](actions.md#page-actions) as a schema page's. `header_actions` lists them, and the header has none unless it does:

- Each action implements `PageAction<CalendarPage>`, with the `definition`, `authorize` and `handle` of a schema page's action, and with its modal, confirmation, key bindings and result.
- `PageActionGroup` gathers several into one menu, with a label, an icon and the trigger's look, as the Settings page groups its tools.
- The page's props carry the actions that the user may see, after each action's `authorize`, visibility and disabled state. A group that has none of them left goes away.
- An action runs at `POST {panel}/{SLUG}/actions/{action}`, under both the page's `authorize` and its own, inside the page's `transaction`. A request for an action that is hidden, disabled or refused gets a `403`, and one for an unknown action a `404`.
- A page that several panels register lists the actions of one panel alone with `in_panel::<P>(|actions| ..)` (see [A resource or a page that several panels share](actions.md#a-resource-or-a-page-that-several-panels-share)).

The renderer draws the actions in the layout's header with its own action components, whether the page's content is a component of the renderer or a custom element, so every custom page gets the header of a schema page. `laravel make:halogen-action Share --page CalendarPage` writes an action for a custom page, authorized by the page's own `authorize`, along with its test. In tests, `call_page_action::<CalendarPage, Share>(..)` runs it as it runs a schema page's action (see [Testing](testing.md#custom-pages)). The Forge's Calendar has no action of its own, so its header holds only the title.

### In several panels

A custom page is a type, so one page serves every panel that registers it, with its props, handlers, actions and access check written once. `custom_page_with::<CalendarPage>(|page| ..)` adds it to a panel as `custom_page` does, and says how that panel shows it, with a `PageOptions`: `slug`, `navigation_label`, `navigation_group`, `navigation_sort` and `navigation_badge`, or `without_navigation_group()`, which leaves the page's item among the items that lead the navigation in a panel that has no such group. Whatever the options leave out is the page's own.

The Forge's contributors' portal shows the staff's Calendar in its top bar, where writers plan their talks and write-ups around the month's meetups:

```rust,standalone_crate
# use app::*;
use halogen::custom::CustomPage;
use halogen::{AssetModule, Panel};
use halogen_react::React;

use crate::admin::pages::CalendarPage;
use crate::models::{Publication, User};
use crate::policies::PortalPolicy;
use crate::write::{DraftResource, Write};

pub fn portal() -> Panel<User, Write> {
    Panel::new(PortalPolicy::view_portal)
        .id::<Write>()
        .path("/write")
        .renderer::<React>()
        .tenant::<Publication>()
        .resource::<DraftResource>()
        // The staff file the Calendar under their Events desk, which the portal doesn't have.
        .custom_page_with::<CalendarPage>(|page| page.navigation_label("Meetups").without_navigation_group())
        .asset_module(AssetModule::new::<React>("/build/halogen-extensions.js").pages([CalendarPage::COMPONENT]))
}
# fn main() {}
```

Each panel routes the page on its own: its `GET`, its header actions and its handlers, under its own path and tenant, so `CalendarPage::url_in::<Write>()` leads to `/write/forge/calendar` under The Forge, and `MoveMeetup::url_in::<Write>()` to the move's handler there. The page's `authorize` and each handler's `authorize` run in every panel that shows the page, and each handler writes in the transaction of the panel that serves the request.

What the page does may differ by panel. `halogen::is_panel::<Write>()` says whether the panel `Write` serves the request (see [The panel in context](panel.md#the-panel-in-context)), so The Forge's `props` give the portal the month's meetups alone, with no posts and no `move_url`: the posts that are out and the meetups' own pages are the staff's, in `/admin`. A URL that the page builds names its panel, as `MoveMeetup::url()` names `Admin`: a page that offers a handler in another panel passes that panel's `url_in::<W>()`.

`laravel make:halogen-page Calendar --custom --panel Write` writes a custom page for the panel `Write` (see [Generating the pieces](#generating-the-pieces)).

## Render hooks

Some components belong to neither a field nor a page, but to the layout around the pages, such as a support chat, a single sign-on link or a banner about the record on screen. A render hook puts a component from an asset module at one of the layout's fixed places, with typed props:

| Hook | Where |
|---|---|
| `HeadEnd` | In the document's `<head>`, for `<meta>`, `<link>` and `<title>`. |
| `BodyEnd` | At the end of the document's body, such as a support chat. |
| `LoginFormBefore`, `LoginFormAfter` | Above and below the login form, such as a link to single sign-on. |
| `RequestPasswordResetFormBefore`, `RequestPasswordResetFormAfter` | Above and below the form that asks for a password reset link. |
| `ResetPasswordFormBefore`, `ResetPasswordFormAfter` | Above and below the form that sets a new password. |
| `SidebarNavStart`, `SidebarNavEnd` | At the start and the end of the sidebar's navigation. |
| `UserMenuBefore`, `UserMenuAfter` | Above and below the user menu. |
| `TopbarStart`, `TopbarEnd` | At the start of the bar above each page, before its breadcrumbs, and at its end, after its search and its bell. |
| `GlobalSearchBefore`, `GlobalSearchAfter` | Before and after the top bar's search. |
| `TenantMenuBefore`, `TenantMenuAfter` | Before and after the tenant menu of a panel with tenants. |
| `ContentBefore`, `ContentAfter` | Above each page's heading, and below its content. |
| `PageHeaderHeadingBefore`, `PageHeaderHeadingAfter` | Above the page's heading, after its breadcrumbs, and below the heading and its description, such as a banner about the record. |
| `PageHeaderActionsBefore`, `PageHeaderActionsAfter` | Before and after the actions of the page's header. |
| `PageHeaderWidgetsBefore`, `PageHeaderWidgetsAfter` | Above and below the widgets at the top of a page. |
| `PageFooterWidgetsBefore`, `PageFooterWidgetsAfter` | Above and below the widgets at the foot of a page. |
| `SubNavigationBefore`, `SubNavigationAfter` | Before and after the sub-navigation of a record's or a cluster's pages. |
| `ListRecordsTabsStart`, `ListRecordsTabsEnd` | At the start and the end of a list's tabs. |
| `ListRecordsTableBefore`, `ListRecordsTableAfter` | Above and below a list's table. |
| `RelationManagerBefore`, `RelationManagerAfter` | Above and below the relation managers of a record's page. |

The component's type implements `HookComponent`, naming its `COMPONENT` and its `Props`, and the component receives the props as `props`, typed as `RenderHookProps`. `Panel::render_hook::<C>(RenderHook::SidebarNavEnd, props)` adds it after anything the hook renders already, on every page, for every user that the hook shows to. The document's hooks and the guest pages' forms also render for guests, so their props are public. The other hooks render only for the users whom the panel admits.

`Panel::render_hook_using::<C>(hook, |hook| ..)` says more about where and for whom the component renders:

- `props(..)` sets its props once, as `render_hook` takes them.
- `props_using(|user| async move { .. })` computes them for the logged-in user on each visit, such as a count of the user's records. The page asks for them in a deferred request once it shows the component, so the computation never slows the page down, and guests never see such a component. In a panel with tenants, the computation runs under the request's tenant, as the page does.
- `visible(ability)` shows it only to the users whom a policy method without a record allows, such as `RedirectPolicy::create`.
- `resource::<R>()` renders it only on the pages of the resource `R`: its list, create, edit, View and related pages. Called again, it adds another resource. A plugin may name a host's resource, and on a panel without that resource, the component renders nowhere.
- `pages([..])` renders it only on those pages, such as `[PageComponent::ResourcesEdit]`.

The Redirects plugin in [Writing a plugin](#writing-a-plugin) uses both kinds: a banner under the heading of a post's edit page, and an editors' notice at the end of the sidebar's navigation whose count each visit computes.

## Custom elements

A custom element is a component that the browser itself defines, through `customElements.define(tag, class)`. Every UI framework can render one, and every framework can produce one. A plain class needs no framework, and Vue's `defineCustomElement`, Svelte's `customElement` option and Lit each produce one in their own documented way. A component written as a custom element therefore runs on every renderer. A plugin that other applications install needs exactly that, since it can't know which renderer draws their panels.

The Redirects plugin's notice at the end of the sidebar is a custom element. The plugin's module registers it under the name that its `HookComponent` gives, with the element's tag and the loader of the file that defines it:

```js
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('RedirectsNotice', 'redirects-notice', () => import('./redirects-notice.js'));
```

The element is a plain class. It defines a `props` property for the props of its render hook, and renders again each time the renderer sets it:

```js
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('./redirects-notice.gen').RedirectsNoticeProps>} Notice */
class RedirectsNotice extends HTMLElement {
    /** @type {Notice['props'] | undefined} */
    #props;

    /** @param {Notice['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        const notice = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
        notice.className = 'px-4 py-2 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden';
        notice.textContent = `Renamed posts keep their old ${this.#props.postPath} links.`;
    }
}

customElements.define('redirects-notice', RedirectsNotice);
```

The plugin's module targets `CustomElements`, so the panel loads it on any renderer, and the plugin's resource, page, navigation item and notice all work wherever the plugin is installed. The magazine's own components, the map picker, the location column and entry, the next meetup and the Calendar, are [React components](#react-components), written for the renderer that The Forge's panels choose.

### The element contract

Every renderer hosts elements by one contract. `@halogenhq/core` types it for each kind of piece as `HalogenFieldElement`, `HalogenColumnElement`, `HalogenEntryElement`, `HalogenWidgetElement`, `HalogenHookElement` and `HalogenPageElement`, each generic over the props that ts-rs exports.

- **Props come in as properties.** The renderer sets the kind's props as properties of the same names on the element: `component`, `value`, `error` and `disabled` for a field, `column`, `value` and `record` for a cell, `props` for a render hook, and so on. It sets them before the element connects, and again in place on every render. The element defines a property, such as a setter that renders again, for each prop it reads. Three props are renamed, because every element has a property of that name already, or a renderer would take it for an ARIA attribute: a field's `id` is `controlId`, the ids that describe it are `describedBy`, and a page's `title` is `pageTitle`.
- **Events go out.** A field announces each value with a bubbling `halogen-change` `CustomEvent` whose `detail` is the value, and the form writes it as it writes a built-in field's. The native `focusout` marks the field touched. A page element may dispatch `halogen-layout` with a `title` and `breadcrumbs` for the layout to show.
- **The lifecycle is the platform's.** `connectedCallback` mounts the element and `disconnectedCallback` unmounts it.
- **The DOM is light.** The element renders into its own children, not into a shadow root. The panel's label points to a field's control by its `id`, and to its descriptions through `aria-describedby`, and neither reaches into a shadow root. The theme's utility classes also style only content outside one.

Around a field element, the panel draws the label, the helper text and the error, as it does around a renderer's component. The element renders only its control, gives that control the `controlId`, and sets its `aria-describedby` from `describedBy`. A page element renders the page's content, and the header with its actions stays the layout's, from the server. A module that fails to load, or that never defines an element with the registered tag, renders as a notice that names the component, and the rest of the page keeps working.

An application keeps its own elements in a module of its `public` directory, which needs no build. `make:halogen-component Name --element` writes them in `public/halogen/` and registers them in `public/halogen/elements.js`, which the panel loads with `AssetModule::new::<CustomElements>("/halogen/elements.js")` (see [Generating the pieces](#generating-the-pieces)).

## React components

A component for the React renderer is a React component, registered by its loader in a module whose target is `React`. It takes the types of its props from `@halogenhq/core`, such as `CustomPageProps<CalendarProps>` for The Forge's Calendar, and renders with the panel's own React, which it reaches through the import map.

### What a component builds with

A component imports Halogen's framework-free pieces from `@halogenhq/core`, and the React renderer's from `@halogenhq/react`:

- `@halogenhq/core` has the types of what each kind of component receives: `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`, `CustomWidgetProps`, `CustomPageProps` and `RenderHookProps`. It also has the schema's types and the formatter of the panel's columns and entries. `formatDate('dateTime', meetup.startsAt, { timeZone })` returns a moment's `text` in the viewer's language and the [panel's time zone](panel.md#time-zones), its `machine` form for `<time dateTime>`, and its `full` form for a tooltip. `formatNumber(fee, { currency: 'VND' })` writes an amount as money.
- `@halogenhq/react` has the panel's UI primitives, such as `Button`, `Card`, `Badge`, `Input`, `Dialog` and `Popover`, which make the component match the panel in light and dark mode and in its accent (see [UI primitives](panel.md#ui-primitives)). It also has `toast()`, which shows a toast in the panel's toaster, and its hooks: `useTimeZone()`, which hands `formatDate` the panel's time zone, `useTranslator()`, `useFormStore()`, and `useIsRequesting()`, which tells whether one of the panel's requests is in flight.
- `@inertiajs/react` has Inertia's `Link`, `router`, `usePage` and `useHttp`, which work on the panel's router and its client.

The Forge's Calendar lays its month out on a `Card`, marks each event's kind with a `Badge`, and links each event with Inertia's `Link`. It links the months around it with `Button`s that render Inertia `Link`s, which reload only its props. An organiser drags a meetup onto another day. The drop sends the move through `useHttp` to the handler's URL, only while `useIsRequesting()` is false, so that the move never races a save for the session. It then shows the handler's message with `toast()` and reloads the props. The map picker builds its coordinates from `Input` and its reset from `Button`.

The primitives run on UI SDK, whose core keeps the page's single stack of open layers. It decides which popup Escape or an outside click closes, where the focus goes back to, and whose shortcuts run. A popover that a component builds from `@halogenhq/react`'s `Popover` joins that stack. Inside one of the panel's dialogs, Escape closes the popover and leaves the dialog open, with the focus back inside the dialog. Popups open in the browser's top layer, where no container of the component can clip them.

A component never imports `@ui-sdk/react` or `@ui-sdk/core` directly. The import map has no entry for UI SDK, so such an import would bundle a second copy of its core into the module, although UI SDK requires a single copy per page. It would also bind the module to a UI SDK beta that the panel moves past when Halogen upgrades. The configuration below leaves `@ui-sdk` external, so such an import fails as soon as the module loads, before any of its code runs. A component that needs a UI SDK primitive which `@halogenhq/react` doesn't export calls for Halogen to export it.

The components' Tailwind utilities are compiled into the panel's [custom theme](panel.md#custom-theme), in one pass with the renderer's stylesheet and against its tokens, and the panel loads the theme in place of the renderer's stylesheet. The Forge's theme reads them from `resources/js/halogen` with `@source '../../js/halogen'`.

### Building the module

An application writes its module and components in TypeScript, typed by the `.gen.ts` files that `cargo test` exports beside them, and builds them with Vite's library mode. The configuration, `vite.halogen.config.ts`, comes from the renderer's template. It leaves external every specifier of the page's import map, Halogen's and the renderer's, such as React and `@tiptap/core`, and UI SDK:

```ts
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [react()],
    // The build writes into the public directory, so it copies none of it there.
    publicDir: false,
    build: {
        outDir: 'public/build',
        emptyOutDir: false,
        lib: {
            entry: 'resources/js/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'halogen-extensions.js',
        },
        rolldownOptions: {
            external: [
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                'react',
                'react/jsx-runtime',
                'react-dom',
                '@inertiajs/react',
                '@halogenhq/react',
                '@tiptap/core',
                /^@ui-sdk\//,
            ],
            // The panel versions each file by its content, so the chunks keep their names from build to build.
            output: { chunkFileNames: 'halogen/[name].js' },
        },
    },
});
```

`npm run build:halogen` runs it once, and `npm run watch:halogen` again on each change. The panel requests the module by its URL, so the build gives it a fixed name, `public/build/halogen-extensions.js`. Each component's chunk gets a fixed name of its own in `public/build/halogen/`, since the panel versions every file by its content. `.asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))` loads the module. The Forge builds its module this way, and commits what the build writes so that it runs without Node.

## Generating the pieces

The generators write each piece for the panel's renderer, from that renderer's templates, or, given `--element`, as a custom element from Halogen's own templates:

```shell
laravel make:halogen-component MapPicker
laravel make:halogen-page Calendar --custom
```

- `make:halogen-component MapPicker` writes a custom field's type in `src/admin/components/map_picker.rs`, its React component in `resources/js/halogen/components/map-picker.tsx`, and its registration, `registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'))`, in `resources/js/halogen-extensions.ts`. `--column` and `--entry` make it a column or an entry.
- `make:halogen-page Calendar --custom` writes a custom page in `src/admin/pages/calendar.rs`, adds it to the admin panel, and writes its component in `resources/js/halogen/pages/calendar.tsx`, registered with `registerHalogenPage`. `--panel Write` writes it for the panel `Write` instead: in `src/write/pages/calendar.rs`, added to that panel after its `.id::<Write>()`, which loads the asset module, with a test that opens it through `app.halogen().panel::<Write>()`.

If the asset module doesn't exist yet, either command creates it with the pipeline that builds and loads it:

- `vite.halogen.config.ts` from the renderer's template, with the externals of the panel's import map, unless the project has one;
- the `build:halogen` and `watch:halogen` scripts in `package.json`, which it creates when the project has none, and otherwise edits in place, keeping its keys, its order and its indentation;
- `.asset_module(halogen::AssetModule::new::<halogen_react::React>("/build/halogen-extensions.js"))` in the panel, unless the panel loads that URL already.

It then prints the line that installs the renderer's package, `@halogenhq/react`, and the packages that the configuration imports: `npm install --save-dev @halogenhq/react @vitejs/plugin-react vite`, which records each at the version that npm resolves. `npm run build:halogen` then builds the module.

`--element` makes the same commands write a framework-free custom element:

- `make:halogen-component MapPicker --element` writes the element in `public/halogen/components/map-picker.js`, with the tag `app-map-picker`, and registers it with `registerHalogenElement` in `public/halogen/elements.js`. `--column` and `--entry` work as they do without `--element`. `--widget` and `--hook` write a widget's content or a render hook's component, which this generator writes only as elements.
- `make:halogen-page Calendar --custom --element` writes the page's element in `public/halogen/pages/calendar.js`, with the tag `app-calendar-page`.

The element module needs no build. If it doesn't exist yet, the command creates it and adds `.asset_module(AssetModule::new::<CustomElements>("/halogen/elements.js"))` to the panel. Each element's template follows [the element contract](#the-element-contract) of its kind. A field's element, for instance, renders an input that its label reaches through `controlId`, and announces each value with `halogen-change`.

`make:halogen-plugin` writes a plugin's asset module as well, as [Starting a plugin](#starting-a-plugin) describes. `halogen:stubs` copies every template into the application, where you change what the generators write (see [Generators](installation.md#generators)).

## Writing a plugin

A plugin is a type that implements `Default` and `Plugin<User, P>`, for the panels `P` that it installs in, whose users are `User`. `P` is `halogen::Admin` unless the plugin names another [panel](panel.md#several-panels), so `Plugin<User>` is a plugin of the admin panel. `Plugin` declares:

- `ID`, which no other plugin of the panel may have;
- `SCHEMA`, the schema version that the plugin's prebuilt bundle was built for, as a literal such as `1`: the version of the `@halogenhq/core` that built it;
- `Config`, the section of the application's configuration that holds the plugin's settings;
- `register`, which gives the panel what the plugin brings, through the panel's own builder methods;
- `boot`, which runs once the application boots, and does nothing unless the plugin says otherwise.

The panel creates the plugin with `Default`, so a plugin has no fields to set in code. Its settings are in its config section, which each deploy sets.

The Forge's Redirects plugin keeps the old links of retitled posts working. A post's slug follows its headline, so without the plugin, a better headline would break every link that readers and search engines keep to the post. The plugin brings the redirects' resource, a page that checks where a reader's link leads, a Search Console link for editors, a banner on a post's edit page that tells its writer that a rename keeps the old link, and an editors' notice in the sidebar of the redirects that lead nowhere, with their list to download. Its components are [custom elements](#custom-elements):

```rust,standalone_crate
# use app::*;
use halogen::schema::PageComponent;
use halogen::{AssetModule, CustomElements, HookComponent, Icon, NavigationItem, Panel, Plugin, RenderHook};
use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::embed::Embedded;
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::plugins::redirects::{
    BrokenLinksNotice, BrokenLinksNoticeProps, CheckLinkPage, RedirectResource, broken_links,
};
use crate::admin::resources::PostResource;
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

/// The banner under the heading of a post's edit page that a renamed post keeps its old link.
pub struct RedirectsNotice;

impl HookComponent for RedirectsNotice {
    const COMPONENT: &'static str = "RedirectsNotice";
    type Props = RedirectsNoticeProps;
}

/// `GET /admin/redirects/broken-links`: the redirects that lead nowhere, as CSV, for an editor.
async fn download(Authenticated(user): Authenticated<User>) -> laravel::Result<String> {
    RedirectPolicy::create(&user).authorize()?;
    let mut csv = String::from("from_path,to_path\n");
    for redirect in broken_links().await? {
        csv.push_str(&format!("{},{}\n", redirect.from_path, redirect.to_path));
    }
    Ok(csv)
}

/// The plugin's bundle, which the binary carries.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/redirects/dist");

#[derive(Default)]
pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    // The schema version that the bundle in `dist` was built for, which its module lists too.
    const SCHEMA: u32 = 1;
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
            .render_hook_using::<RedirectsNotice>(RenderHook::PageHeaderHeadingAfter, |hook| {
                hook.props(RedirectsNoticeProps {
                    post_path: config.post_path.clone(),
                })
                .resource::<PostResource>()
                .pages([PageComponent::ResourcesEdit])
            })
            .render_hook_using::<BrokenLinksNotice>(RenderHook::SidebarNavEnd, |hook| {
                hook.props_using(|_editor: User| async move {
                    Ok(BrokenLinksNoticeProps {
                        count: broken_links().await?.len(),
                        url: laravel::url::route(download, ())?,
                    })
                })
                .visible(RedirectPolicy::create)
            })
            .authenticated_routes(|route| {
                route.get("/redirects/broken-links", download);
            })
            .asset_module(
                AssetModule::embedded::<CustomElements>("redirects", BUNDLE, "redirects.js")
                    .components([RedirectsNotice::COMPONENT, BrokenLinksNotice::COMPONENT])
                    .stylesheets(["redirects.css"])
                    .schema(1),
            )
    }

    /// Refuses to start with a post path that the website can't serve a post under.
    async fn boot(&self, _panel: &Panel<User>, config: &RedirectsConfig) -> laravel::Result<()> {
        let path = &config.post_path;
        match path.starts_with('/') && path.ends_with('/') && !path.contains(['?', '#']) {
            true => Ok(()),
            false => Err(laravel::Error::msg(format!("REDIRECTS_POST_PATH `{path}` isn't a path such as `/posts/`"))),
        }
    }
}
# fn main() {}
```

`Panel::new(..).plugin::<Redirects>()` installs the plugin. Once the application's configuration is final, the panel registers its plugins in the order they were added, handing each `register` its section. A plugin may add another plugin, which registers after it. A plugin is bound to the panel that it is added to, so `.plugin` comes after the panel's `.id::<W>()`, and the panel fails to boot otherwise.

What a plugin adds is the panel's like anything else. Its resources and pages may join a [cluster](panel.md#clusters): the Redirects plugin lives inside The Forge, so its resource and its link checker join the application's Website cluster, beside the Settings page.

### Configuration

The config section is a struct that derives `laravel::config::Section`, with fields that read the environment, as `REDIRECTS_POST_PATH` does. An application discovers the sections of the plugins in its own crate along with its own sections. A plugin crate discovers its section in its service provider's `config`, through `config.discover(env!("CARGO_CRATE_NAME"), env)`, and the application adds that provider. If a plugin's section isn't set, the panel refuses to boot. A plugin without settings needs no section, with `type Config = ()`.

### Routes

A plugin's or an application's own endpoints mount under the panel's path, behind its middleware stack: the session, the locale, Inertia, the CSRF check and the Content Security Policy.

- `routes(|route| ..)` mounts them for guests and users alike.
- `authenticated_routes(|route| ..)` mounts them for the panel's logged-in users alone, behind its access rule as its own pages are. A guest is sent to the login page, and a user whom the panel refuses gets a `403`. The Redirects plugin's CSV download is one, and the handler checks the editor's policy itself.

A route answers ahead of the resources' `/{resource}`, so its fixed path wins over a slug. In a panel with [tenants](panel.md#tenancy), both stay at the panel's own path, outside every tenant, as the Redirects plugin's `/admin/redirects/broken-links` does: they belong to the user rather than to a tenant, so no tenant is identified there, `halogen::tenancy::key` fails, and a tenant-owned resource reaches none of its records. What reads a tenant's records is a page of the panel, which answers under the tenant.

### Stylesheets

`AssetModule::stylesheets([..])` lists the stylesheets that the page links with a module, after Halogen's own stylesheet, so that their rules win over the panel's at equal specificity: paths in the bundle for an embedded module, such as `redirects.css`, and paths of the public directory for an application's module. `Panel::stylesheet(url)` links one from every page, a path of the public directory, such as `/build/print.css`, or a URL on another origin, such as a web font's, which the panel's Content Security Policy must allow in `style-src`. Each loads at its content hash, which joins the panel's Inertia version as a module's hash does, and the panel fails to boot when a file is missing or the policy doesn't allow an origin.

### Booting

`Plugin::boot` runs once the application boots, after the panel's boot check passed, with the panel as its plugins made it and the plugin's section: the place to check a setting that no type can, or to warm a cache that the plugin's pages read. An error stops the application's startup. The Redirects plugin refuses a post path that the website can't serve a post under, since every rename would then keep a redirect that leads nowhere. `Panel::boot_using(|panel| ..)` does the same for the application, after the plugins booted.

### The plugin's bundle

A plugin's asset modules travel inside its binary, so the application copies nothing into `public`. `laravel::embed!` embeds the directory of the built bundle, and `AssetModule::embedded::<CustomElements>("redirects", BUNDLE, "redirects.js")` serves it under `/vendor/redirects/`, the way a package's assets are served. The module imports its files by relative paths. The import map loads the module and each of its files at the embedded file's content hash, which enters the panel's Inertia version as an application module's hash does.

The module's target decides which renderers the plugin runs on. A module of custom elements, such as the Redirects plugin's, runs on all of them. A module of one renderer, such as `AssetModule::embedded::<React>(..)`, is built like an application's module, with the same specifiers left external, UI SDK included, and with components that build on `@halogenhq/react`. A plugin meant for more renderers brings one such module per renderer. `.components([..])` and `.pages([..])` list what each module registers, so that the boot can check that every component the plugin renders has a module behind it on the panel's renderer.

`.schema(n)` lists the schema version that the module's bundle was built for. A plugin's modules must list it, the same as its `SCHEMA`, so that a bundle built before a change of the schema never draws a page. An application's own module, which builds with the application, may list it too, and must then list this Halogen's `halogen::schema::VERSION`.

### Write events

Beyond the panel's builder, a plugin can listen to the panel's [write events](resources.md#transactions-and-write-events), which the writes of every resource dispatch. The Redirects plugin listens through `at_dispatch` listeners, which run inside the transaction of the save:

- on `RecordUpdated`, it records a retitled post's old link, so that the retitling and its redirect commit or roll back together;
- on `RecordCreated`, it refuses a new post a link that is another post's old link or an editor's redirect, since its readers would land on the wrong post.

An `at_dispatch` listener runs inside the request that wrote, so in a panel with tenants it reads the request's tenant with `halogen::tenancy::key`.

### A plugin of any panel

`Plugin<User>` installs in the admin panel alone. A plugin that installs in another panel implements `Plugin<User, Write>`, and one that installs in any panel implements it for every `P: PanelId`, and for every user type when it ships as a crate for other applications:

```rust,standalone_crate
use halogen::{Icon, NavigationItem, Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use serde::Serialize;

/// Links each panel that installs it to the report of the links that its checker found broken.
#[derive(Default)]
pub struct LinkChecker;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for LinkChecker {
    const ID: &'static str = "link-checker";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.navigation_item(
            NavigationItem::new("Link report")
                .url("https://links.example/report")
                .icon(Icon::Link)
                .open_url_in_new_tab(),
        )
    }
}
# fn main() {}
```

Each panel that adds the plugin with `.plugin::<LinkChecker>()` registers it on its own, with its section, its routes and its boot. A plugin that differs by panel reads which one it registers in from its type parameter, or from the request with `halogen::is_panel::<Write>()` (see [The panel in context](panel.md#the-panel-in-context)).

In a panel with [tenants](panel.md#tenancy), each resource that a plugin adds says whose its records are, as the application's own resources do (see [Resources](resources.md#tenants)): `tenant = Publication, tenant_ownership_relationship = ..` for the records of one tenant, or `without_tenant_scope` for records that every tenant shares, as the Redirects plugin's resource does, since the magazine's website keeps one set of old links for both titles. A resource that declares neither fails the panel's boot, naming it. A plugin crate that can't know an application's tenants shares its records with `without_tenant_scope`, or keeps them in a [record store](resources.md#records-from-a-store) that reads the request's tenant itself.

### Starting a plugin

```shell
laravel make:halogen-plugin Redirects
laravel make:halogen-plugin LinkChecker --crate --element
```

`make:halogen-plugin Redirects` starts a plugin of the admin panel inside the application, in `src/admin/plugins/redirects.rs`, with an empty config section, and adds it to the panel. `--crate` starts a plugin crate under `packages/` instead, for other applications to install: a plugin for every panel `P` of any user type, with the service provider that discovers its section. The command then prints the steps that install the crate in the application: `cargo add --path`, its provider in `src/app.rs`, and `.plugin::<..>()` on the panel.

In both cases, the plugin embeds a `dist` directory beside its code, which holds its asset module, and its `SCHEMA` is this Halogen's schema version as a literal, which its module lists too:

- By default, the module is for the panel's renderer, `AssetModule::embedded::<React>(..)` with `halogen-react`. It starts empty, waiting for the plugin's components, and the command reminds you to build them into that directory and list them in `.components([..])`.
- With `--element`, the module is for `CustomElements`. The plugin starts with a notice at the end of the sidebar's navigation, made of its `HookComponent`, its typed props and its custom element, registered in the module and listed in its manifest, so the plugin runs on every renderer from its first line.

The command also writes `tests/redirects_plugin.rs`, which runs [the boot's checks](#what-the-boot-checks) on the plugin with the panel's renderer.

## What the boot checks

A plugin is code that the application didn't write, so the panel checks it while booting. It refuses to start, with a problem that names the plugin, when:

- the plugin's `SCHEMA` isn't this Halogen's schema version, or one of its asset modules lists another version or none;
- another plugin has the same ID, or the panel adds the plugin twice;
- the application hasn't set the plugin's config section;
- the panel's `.id::<W>()` follows the plugin, which is bound to the panel that it was added to;
- an embedded asset module's namespace isn't a plain name such as `redirects`, or is one that the panel reserves, `halogen` or a renderer's `halogen-{id}`, or the bundle doesn't contain the module's file or one of its stylesheets;
- a slug of one of the plugin's resources or pages already belongs to another resource or page;
- a render hook, a custom field, column, entry or widget, or a custom page of the plugin names a component that no module the panel loads lists, whether a module of the panel's renderer or one of custom elements;
- in a panel with tenants, one of the plugin's resources says nothing of whose its records are, or names tenants of another type;
- something that the plugin adds fails its own check, as it would in the application's code.

A plugin without components of its own, built only from resources, schema pages, navigation items and render hooks of the schema, passes on every renderer. Its `boot` runs after these checks pass, and its error stops the startup too.

In a test, `halogen::testing::assert_plugin_conforms::<User, Redirects, React>()` runs these checks on a panel `Admin` of its own, without tenants, drawn by the renderer that it names. It also checks that the schema of each of the plugin's resources and render hooks reads back as the types that the renderer is generated from (see [Testing](testing.md#the-boot-check)). A plugin of another panel, or one whose resources a tenant owns, is checked by the boot of the application's own panel, which the `panel_boots` test that `halogen:install` writes runs. The schema's version, and what it promises a plugin from one release to the next, are in [Version support](version-support.md#the-schema).
