# Panel configuration

- [Introduction](#introduction)
- [The Forge's panel](#the-forges-panel)
- [Branding and theme](#branding-and-theme)
- [Custom theme](#custom-theme)
- [Icons](#icons)
- [Navigation](#navigation)
- [Layout](#layout)
- [Languages](#languages)
- [Time zones](#time-zones)
- [Authentication pages](#authentication-pages)
- [Requests and writes](#requests-and-writes)
- [Errors and breadcrumbs](#errors-and-breadcrumbs)
- [The dashboard](#the-dashboard)
- [Widgets](#widgets)
- [Schema pages](#schema-pages)
- [Database notifications](#database-notifications)
- [Reference](#reference)

## Introduction

A panel is a Laravel for Rust service provider that mounts its pages, its login page and its assets at `/admin`, under a middleware stack of its own: cookies, the session, CSRF protection and Inertia. The application registers it in `src/app.rs` with `providers.add(admin::panel())`, which `halogen:install` writes, and never in its `web` routes (see [Installation](installation.md)).

`Panel<User>` is typed by the user model, which logs in through the application's session guard with the model's login field and password. `Panel::new` takes the access rule, a policy method without a record, such as `AdminPolicy::view_panel`. It runs on every request of a logged-in user, so a user who loses access is out on their next click. `halogen::any_user` lets every logged-in user in, for development only, and [`halogen:doctor`](deployment.md#checking-a-release) flags it in any other environment.

## The Forge's panel

The Forge's panel, with three of its ten resources and without its Vietnamese messages, which [Languages](#languages) adds:

```rust
# use app::*;
use halogen::{
    Colors, HasLabel, Icon, IconAlias, MenuItem, NavigationGroup, NavigationItem, Panel, ResourcePage, ThemeColor,
};
use laravel::http::StatusCode;
use laravel::http::middleware::CacheHeaders;

use crate::admin::actions::ClearMyDrafts;
use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::admin::{dashboard, pages, plugins, profile, resources};
use crate::models::{DatabaseNotification, PostPolicy, User};
use crate::policies::AdminPolicy;

/// The Forge's panel, where the magazine's staff run its newsroom, events and audience. It takes the
/// magazine's name, "The Forge", from `APP_NAME`.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("2rem")
        .brand_logo_collapsed("/logo-mark.svg")
        .favicon("/favicon.ico")
        .touch_icon("/apple-touch-icon.png")
        .manifest()
        .theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))
        .colors(Colors::new().primary("#1447e6"))
        .icons([(IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil"))])
        .password_reset()
        .email_verification()
        .database_transactions()
        .navigation_groups([
            NavigationGroup::new(Desk::Newsroom).icon(Icon::Newspaper),
            NavigationGroup::new(Desk::Events).icon(Icon::CalendarDays),
            NavigationGroup::new(Desk::Audience).icon(Icon::Mail).collapsible(),
            NavigationGroup::new(Desk::Administration).icon(Icon::Settings).collapsed(),
        ])
        .navigation_item(
            NavigationItem::new("New post")
                .url_using(|_| PostResource::url(ResourcePage::Create))
                .icon(Icon::FilePlus)
                .group(Desk::Newsroom)
                .sort(1)
                .visible(PostPolicy::create),
        )
        .navigation_item(
            NavigationItem::new("Analytics")
                .url("https://analytics.theforge.example")
                .open_url_in_new_tab()
                .icon(Icon::ChartLine)
                .group(Desk::Administration)
                .visible(AdminPolicy::view_analytics),
        )
        .user_menu_items([MenuItem::new("Style guide")
            .url("https://theforge.example/style-guide")
            .open_url_in_new_tab()
            .icon(Icon::BookOpen)
            .visible(AdminPolicy::view_style_guide)])
        .user_menu_items([MenuItem::action::<ClearMyDrafts>()])
        .user_name(|user: &User| format!("{} ({})", user.name, user.role.label()))
        .user_avatar(User::avatar_url)
        .unsaved_changes_alerts()
        .error_notification(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Too large to save",
            "Images must be under 16 MB: export a smaller one and try again.",
        )
        .database_notifications::<DatabaseNotification>()
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
        .timezone("Asia/Ho_Chi_Minh")
        .timezone_using(|user: &User| user.timezone.clone())
        .locale_using(|request, user: Option<&User>| match user {
            Some(user) => Some(user.locale.clone()),
            None => {
                let language = request.header("accept-language")?.split([',', ';']).next()?;
                Some(language.trim().to_owned())
            }
        })
        .dashboard::<dashboard::AdminDashboard>()
        .resource::<resources::PostResource>()
        .resource::<resources::CommentResource>()
        .resource::<resources::CategoryResource>()
        .page::<pages::SettingsPage>()
        .custom_page::<pages::CalendarPage>()
        .profile::<profile::ProfilePage>()
        .asset_module("/build/halogen-extensions.js")
        .theme("/build/halogen/theme.css")
        .plugin::<plugins::Redirects>()
        .readiness_route()
}
# fn main() {}
```

Each resource, page, dashboard and plugin joins the panel by its type, as `.resource::<PostResource>()` and `.plugin::<Redirects>()`, and the panel builds it. The options that a deployment may set, such as the path, the brand name, a logo's, a font's or the theme's URL, the locale, the time zone, a navigation item's or a user menu item's label and URL, the sidebar's widths and an asset module's URL, take a `&'static str` or an owned `String`, so that their values can come from the configuration or the environment. The sections below take the options in turn, and [the reference](#reference) lists them all.

## Branding and theme

`brand_name` names the panel in the sidebar and the page titles. Without it, the panel takes the application's name, `APP_NAME`, which it reads from the configuration when it registers: The Forge's `.env` names it. `brand_logo` shows a logo in its place, on the login page too, `dark_mode_brand_logo` another one in dark mode, and `brand_logo_height` sets their height, `1.5rem` by default; the brand name stays the logo's text alternative. `brand_logo_collapsed` shows a smaller mark in the [collapsed sidebar](#navigation). `favicon` sets the icon of the panel's browser tabs.

`touch_icon("/apple-touch-icon.png")` gives phones the panel's icon for their home screens, and `theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))` colors the browser's chrome around the page in the theme that the page shows. `manifest()` serves a web app manifest at `{panel}/manifest.webmanifest`, made of the brand name, the touch icon and the theme color, so that the panel installs as an app of its own.

Halogen's look is the Precision design system: graphite surfaces, one cobalt accent, Inter and JetBrains Mono, compact controls that grow to 44 px on a touch screen, and motion that stops under the system's reduced-motion setting. Every color, surface, line, font, radius, shadow, duration and density is a CSS variable of its stylesheet, in light and dark mode, which a [custom theme](#custom-theme) may override. Every text color reads at 4.5:1 on what it sits on, and every control's boundary and focus ring at 3:1.

`colors(Colors::new().primary("#1447e6"))` replaces Precision's accent with a brand color. A brand color is any opaque CSS color: a hex such as `#1447e6`, a name such as `royalblue`, or `rgb(20 71 230)`, `hsl(225 84% 49%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0 1 0)`; a color outside sRGB keeps its lightness and hue and loses chroma until it fits. The panel derives the color's shades in both modes from it: the solid of buttons, switches and selections, white or near-black text on it, its hover, the subtle background of badges and callouts, and its text on the page; the primary color gives the focus ring and the charts' first color too. Each shade keeps the brand's hue and moves lighter or darker until it passes those ratios on Precision's surfaces. `success`, `warning`, `info` and `danger` replace the other colors that `Color` names the same way, and `gray` the neutral of gray badges, switches and buttons, while the page's surfaces and text keep Precision's graphite. A translucent color, or text that isn't a CSS color, panics as the panel is built, so a typo fails the boot.

Halogen serves Inter and JetBrains Mono from a stylesheet of their own, which every page links beside its main stylesheet. `font(Font::new("Lexend").url("/fonts/lexend.css"))` sets the panel's text in another family, `mono_font` its code and slugs, and `serif_font` the theme's serif. The panel's Content Security Policy loads fonts and stylesheets from its own origin only, so the application serves the font's `@font-face` stylesheet and files itself, such as a Fontsource package's; a font that the system has, or whose `@font-face` rules the custom theme holds, needs no URL. A family that holds a quote, a backslash, `;`, `{`, `}`, `<` or `>` fails the boot.

The user menu switches between the light, dark and system themes. The choice lives in an `appearance` cookie, which the panel reads to render each page in its theme from the first paint, with no script in `<head>`. The system theme follows the browser's client hint; in a browser that sends none, it follows the color scheme that the bundle found on an earlier page, so only a first visit may paint light before it turns dark.

`default_theme_mode(ThemeMode::Dark)` sets the theme of a user who hasn't chosen one, the system's unless set. `without_theme_switcher()` leaves the choice out of the user menu, so every page has the default theme, and `without_dark_mode()` and `force_dark_mode()` show every page light or dark, without the choice.

## Custom theme

The application's own components, the custom pages, fields, columns, entries and widgets of its [asset module](plugins.md#asset-modules), style themselves with Tailwind's utilities. Halogen's stylesheet, which the crate serves, holds only the utilities that Halogen's own components use. A custom theme compiles Halogen's stylesheet together with the application's components, in one Tailwind pass, and the panel loads it in place of Halogen's. `laravel make:halogen-theme` writes the theme's entry, `resources/css/halogen/theme.css`, and adds `.theme("/build/halogen/theme.css")` to the panel:

```css
@import '@halogenhq/react/app.css';

/* Your components, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
```

`@halogenhq/react/app.css` is Halogen's whole stylesheet: Tailwind, the Precision tokens, the preset that maps them to utilities, and Halogen's components as a source of their own, which Tailwind scans wherever npm installs the package. `@source` adds the application's components, those under `resources/js/halogen` unless you change it. Their `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` read the panel's CSS variables, so they follow light and dark mode, `colors` and `font`, and the `dark:` variant follows the panel's theme. One compile orders every utility as Tailwind orders it, so a class of the application's component never outranks a variant of Halogen's, such as a checked radio's border. The Tailwind CLI builds the theme into the public directory, once for a deploy or with `--watch` while you work:

```sh
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The theme holds the classes of Halogen's components, so rebuild it when you update Halogen, as well as when your components change. The page loads the theme at its content hash, as `?id=`, which joins the panel's Inertia version, so a deploy that changes it reloads the pages that browsers have open. A URL that isn't a path of the public directory, or a theme that isn't there when the server starts, fails the boot. Halogen's fonts stay in their own stylesheet beside the theme, at Halogen's URLs. Below its import, the theme may override the tokens themselves under `:root` and `.dark`, such as `--radius` or `--card`; the `colors` and the fonts apply after it. The Forge's theme compiles the utilities of its Calendar and next meetup, which lay out the month's grid and the meetup's details, from the plain ES modules in its `public/build/halogen`, and `npm run build:theme` rebuilds it.

`@halogenhq/react` exports the panel's UI primitives, the shadcn/ui components on Base UI that it draws with: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup` and `Tooltip`, with their parts, and `Icon`. The page's import map gives an asset module the panel's own copy, so a component of the application that uses them looks like the panel's, in both modes and its accent, without a copy of shadcn/ui; their classes are Halogen's, so the stylesheet has them with or without a theme. The Forge's Calendar sits on a `Card` and marks each event's kind with a `Badge`.

A theme restyles the panel's own parts through the attributes that mark them, which keep their names and places from release to release:

| Attribute | Marks |
|---|---|
| `data-halogen-layout` | The layout's root, around the sidebar and the page. |
| `data-halogen-navigation` | The sidebar's navigation. |
| `data-halogen-page-header` | A page's heading and its header actions. |
| `data-halogen-table` | A table, with its tabs, search, filters and pagination: a resource's list, a relation manager's or a table widget's. |
| `data-halogen-form` | A form's grid of fields. |

```css
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

## Icons

`icons([(IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil"))])` replaces an icon that the panel shows of its own, by the place it shows in, with a lucide icon, such as `Icon::TextSearch`, or one that the application's asset module draws. The Forge leads its sidebar to the dashboard under the anvil of its logo.

| `IconAlias` | Place |
|---|---|
| `DashboardNavigationItem` | The dashboard's item in the sidebar. |
| `SidebarGroupCollapseButton` | The chevron of a collapsible group of the sidebar. |
| `TopbarOpenDatabaseNotificationsButton` | The bell of the [database notifications](#database-notifications). |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | The user menu's theme choices. |
| `UserMenuLogoutButton` | The user menu's logout. |
| `TablesSearchField`, `TablesFiltersTriggerButton` | A table's search field and the button that opens its filters. |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | The built-in [actions](actions.md), on a record and on the selected records. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | A [relation manager](resources.md#relation-managers)'s actions. |

`Icon::custom("forge-anvil")` names an icon that the asset module registers with `registerHalogenIcon`, a React component that draws an SVG and passes on the props it receives, such as the `className` that sizes it. It goes wherever a lucide icon goes: a place above, a navigation item or group, an action, a column or an entry. Its name is kebab-case, which a `const` checks as it compiles and any other call as it runs; an icon that no module registers leaves an empty space of an icon's size, and a name registered twice throws.

```js
import { createElement as h } from 'react';
import { registerHalogenIcon } from '@halogenhq/react/registry';

registerHalogenIcon('forge-anvil', (props) =>
    h(
        'svg',
        { xmlns: 'http://www.w3.org/2000/svg', viewBox: '0 0 28 32', fill: 'currentColor', ...props },
        h('path', { d: 'M4 10h20v4h-6v14h-8V14H4z' }),
        h('path', { d: 'M6 4h16l2 4H4z', opacity: 0.55 }),
    ),
);
```

## Navigation

The sidebar lists the dashboard, then each resource and page in the order the panel adds them, inside the groups that their `navigation_group` names. A group is a value of a type of your own, usually an enum that derives `halogen::HasLabel`, as The Forge's desks, `Desk::Newsroom` to `Desk::Administration`, so a misspelt group doesn't compile. `navigation_groups` orders the groups and gives them icons; `collapsible()` lets users fold one and `collapsed()` starts it folded, and the browser keeps which groups each user folded. A group with an icon shows it beside its heading, in place of its items' icons, and a group that `navigation_groups` leaves out follows the others, without an icon. Within a group, the items with a `navigation_sort` come first, lowest first. `navigation = false` leaves a resource or page out of the sidebar, and its pages stay reachable.

`navigation_item(NavigationItem::new("Analytics").url(..))` adds a link of your own, with an `icon`, a `group`, a `sort`, `open_url_in_new_tab()` and `visible(AdminPolicy::view_analytics)`, which shows it only to the users whom the policy method allows. `url_using(|user| ..)` gives its URL per user, or from a typed target, as The Forge's "New post" item links to `PostResource::url(ResourcePage::Create)`; an item without a URL fails the boot. `badge(|user| async ..)` gives it a badge. A resource's [navigation badge](resources.md#labels-urls-and-navigation), a schema page's `navigation_badge` and an item's `badge` load after the page, and `Badge::tooltip` says what one counts.

The sidebar is a navigation landmark whose links mark the current page. Its toggle in the header, or `Ctrl`/`⌘`+`B`, collapses it to a strip of icons, where each group with an icon becomes one menu of its items, a badge becomes a dot and `brand_logo_collapsed` replaces the logo; it stays collapsed on the user's next visits. `sidebar(Sidebar::new().fully_collapsible())` collapses it out of the page instead, `without_collapsing()` keeps it open, `width(..)` and `collapsed_width(..)` set its widths as CSS lengths, and `breakpoint(..)` sets the width below which it opens over the page, with a close button (see [Layout](#layout)).

The user menu sits at the foot of the sidebar. `user_menu_items` adds a group of items to it, above its theme choice and logout, each call a group of its own. An item is a link, with an `icon`, a `color`, `open_url_in_new_tab()` and its own `visible`, or `MenuItem::action::<ClearMyDrafts>()`, a typed `UserMenuAction` that runs for the user at `{panel}/user-menu/actions/{name}`, after its confirmation or modal when it has one, as The Forge's writers clear their drafts (see [User menu actions](actions.md#user-menu-actions)). The profile's item takes its page's navigation label, and the theme choice and logout take their words from the [translations](#languages). `user_name` names the logged-in user in the menu, in place of the model's `name`, and `user_avatar` gives the URL of their image, in place of their initials. `user_menu_position(UserMenuPosition::Topbar)` moves the menu to the bar above the page, and `without_user_menu()` leaves it out.

## Layout

A page's content keeps to the middle of the window, while the bar above it spans the window. `max_content_width` bounds the content with a `halogen::Width`, the scale that [modals](actions.md#modals-and-input) take too: from `Width::Small` (24rem) to `Width::SevenExtraLarge` (80rem, 1280 px), the default, or `Width::Full`, which lets the content fill the window. A resource sets its own width with `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument of `#[halogen::page]`, and a [custom page](plugins.md#custom-pages) with `const MAX_CONTENT_WIDTH`: The Forge's posts and meetups, its widest lists, and its calendar, a month grid, fill the window. `simple_page_max_content_width(Width::Medium)` widens the login, password reset and email verification pages, which are `Width::Small` unless set.

The layout holds at every width down to a phone, and a wide table scrolls sideways in its own box rather than widening the page. Below the `lg` breakpoint (1024 px), the sidebar opens over the page from its toggle, which gives a portrait tablet the whole width for the page; `sidebar(Sidebar::new().breakpoint(Breakpoint::Md))`, with `halogen::table::Breakpoint`, moves that point, for a sidebar `without_collapsing()` too. The bar above the page sticks to the top as the page scrolls. A long heading wraps, with the page's header actions under it when they don't fit beside it, and the [breadcrumbs](#errors-and-breadcrumbs) truncate rather than wrap. Below `sm` (640 px), a link back to the first crumb that links somewhere, such as "Back to Posts", stands for the breadcrumbs, and a page header with three actions or more keeps the first as a button and folds the others into one menu.

## Languages

Halogen's own messages are English, from its `en` catalog, [`resources/lang/en.json`](../resources/lang/en.json). `translations(locale, json)` adds a locale's messages, or with `en`, rewords some of the English ones: the JSON is an object over the catalog's keys, such as `{ "resources.created": "Đã tạo." }`. A key that it leaves out keeps its English message, and a misspelt key fails the boot. A plural message has a form per CLDR category (`key.one`, `key.other`, …), and `layout.direction` sets `<html dir>`. The Forge adds its Vietnamese messages with `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))`.

`locale("vi")` shows the whole panel in a locale whose messages the panel has, `en` by default. `locale_using(|request, user| ..)` picks each request's locale, such as from the user's settings or the `Accept-Language` header. A locale without messages, or `None`, falls back to `locale`, and a regional tag takes its language's messages, as `vi-VN` takes `vi`'s. The Forge is a Hanoi newsroom: each staff member's language, or else the browser's.

The labels that you set are your application's own messages. Written as words, as `label("Starts")`, a label shows as it is in every locale. An application that shows its words in more than one language keeps them in a catalog of its own: an enum whose variants are the keys, which `#[derive(Catalog)]` gives each locale's messages, a flat JSON object from keys to messages as Halogen's catalogs are. A variant's key is its name in snake case, or its `#[key("..")]`. A builder's `label` takes a variant in place of words, so the compiler checks each key, and the panel shows its message in the request's locale, or else in `en`:

```rust
# use app::*;
use halogen::i18n::Catalog;
use halogen::table::{Table, TextColumn};

use crate::models::Post;

/// The words that the newsroom's pages show beside Halogen's messages.
#[derive(Clone, Copy, Catalog)]
#[catalog(
    en = r#"{ "headline": "Headline", "word_count": "Words" }"#,
    vi = r#"{ "headline": "Tiêu đề", "word_count": "Số chữ" }"#,
)]
pub enum Newsroom {
    #[key("headline")]
    Title,
    WordCount,
}

fn table(table: Table<Post>) -> Table<Post> {
    table.columns((TextColumn::new(Post::title).label(Newsroom::Title),))
}
# fn main() {}
```

An application keeps each locale's messages in a file, as `en = include_str!("../lang/newsroom/en.json")`, and `.catalog::<Newsroom>()` registers the catalog with the panel, which then fails to boot when a locale of the panel, `en` or one that `translations` adds, has no messages in the catalog or lacks the message of a key, and when the catalog's messages name a key that it doesn't declare, as a misspelt key's. Fields, columns, filters, table tabs, entries, export columns and actions take a key as their label. A key's `Display` and its `message()` give its message in the request's locale to the application's own code, such as a `HasLabel` enum's labels, and `message_with(&[("count", &3)])` replaces its `:name` placeholders. A label that the resource macro, a page or a navigation item takes as a constant, such as a resource's `model_label` or a custom page's `TITLE`, shows as it is.

## Time zones

The panel shows and reads dates in one time zone, whatever the browser's: its date and time columns and entries, its pickers of instants, the days of its date filters and the timestamps of its exports. `timezone("Asia/Ho_Chi_Minh")` sets it, as an IANA name, and a name that the zone database doesn't know fails the boot; it is UTC unless set, the zone of laravel-rust's clock. `timezone_using(|user| ..)` picks a logged-in user's zone, such as from their settings, and a user whose zone is `None`, or a name that the database doesn't know, keeps the panel's, as a guest does. The Forge is a Hanoi newsroom whose staff away from it read their times in their own zone, which an admin sets on the Staff form.

A picker of an instant reads what the user types in the zone, names the zone beside its input and sends the instant in UTC, and its `min_date` and `max_date` are days of the zone. `DateTimePicker::timezone` gives one picker a zone of its own, as The Forge's meetups run on Hanoi time for every organiser (see [Dates and times](fields.md#dates-and-times)). A date without a time, a `civil::Date` column's, and a wall time, a `civil::DateTime` column's, have no zone and read the same everywhere. An export writes each instant in ISO 8601 with the zone's offset, as `2026-03-05T03:00:00+07:00`, and a queued export keeps the zone of the request that started it.

The application's own code reads the request's zone with `halogen::i18n::timezone()`, as The Forge's Calendar sorts the month's posts and meetups into the user's days, and its components with `useTimeZone()`, whose zone `formatDate` takes, so that they show a moment as the panel's columns do (see [Asset modules](plugins.md#asset-modules)).

## Authentication pages

The panel has its own login page at `{panel}/login`. It logs a user in when the access rule lets them in, and otherwise answers as for a wrong password, so it doesn't tell who has an account. Failed attempts are throttled per login and per IP address (see [Security](security.md#panel-access)). `without_login()` sends guests to the application's own login page instead, the handler marked `#[laravel::auth::page(login)]`.

- `login_rate_limit(Limit::per_minute(10))` throttles the failed logins from one IP address, whatever login they try, to that limit rather than five a minute.

- `password_reset()` adds a "Forgot password?" link to the login page. `{panel}/forgot-password` emails a link to `{panel}/reset-password/{token}` with laravel-rust's `ResetPasswordEmail`, which the queue sends, so a worker must run. Every request gets the same answer. A link works once, for 60 minutes, and a reset logs the user out of their other sessions.
- `email_verification()` keeps users who haven't verified their email address on `{panel}/verify-email`, which offers to send them a new link, until they have. The user model derives `MustVerifyEmail`, and the link opens the application's page marked `#[laravel::auth::page(verify_email)]`, which brings the user back to the panel.
- `profile::<ProfilePage>()` adds a [schema page](#schema-pages) that edits the user's own record, first in the user menu. Below its form, the page offers to change the password, which asks for the current one and logs the user out of their other sessions. With `email_verification()`, a save that leaves the email unverified sends a link at once. `laravel make:halogen-page Profile --profile` writes one.

## Requests and writes

- `database_transactions()` runs each write of the panel in a database transaction, with its hooks, relationship syncs and write events' `at_dispatch` listeners (see [Resources](resources.md#transactions-and-write-events)).
- `unsaved_changes_alerts()` asks before leaving a create or edit form with unsaved changes, by a link or by closing or reloading the tab.
- `middleware(..)` adds middleware to every panel route, the login page included, after Halogen's own, so it can read the request's CSP nonce. `auth_middleware(..)` adds middleware to the routes of logged-in users only: The Forge never lets the browser store a logged-in user's pages.
- `content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))` adds sources to the panel's strict Content Security Policy (see [Security](security.md#content-security-policy)).
- `without_history_encryption()` keeps the pages unencrypted in the browser's history, for a panel served over plain HTTP (see [Security](security.md#history-encryption)).
- `max_pending_upload_bytes(64 * 1024 * 1024)` caps the bytes of the uploads that one user's saves haven't taken yet (see [Security](security.md#file-uploads-and-rich-editor-attachments)).
- `files_disk("local")` keeps the panel's own files, the uploads that wait for a save and the exports' and imports' files, on a private disk other than the default one, and `allow_public_files_disk()` lets that disk be public (see [Security](security.md#exports-and-imports)).
- `path("/backoffice")` mounts the panel somewhere other than `/admin`.

## Errors and breadcrumbs

A page that fails, such as a record that doesn't exist (`404`) or an edit page that the policy denies (`403`), renders inside the panel's layout for the users whom the panel lets in: with the sidebar, breadcrumbs to the sidebar item that the URL belongs to, a message for the status, the policy's own for a `403`, and links back and to the dashboard. Anyone else gets an error page of its own, which offers a guest the login.

The panel tells the outcome of a write in a toast, Base UI's, at the foot of the window, on its right from `sm` up: its status's icon, its title and body, its actions and a close button. A failed save stays on its form with a toast rather than an error page. So does a request that the server refuses before the panel sees it, which Inertia would otherwise show in a dialog: a method that the route doesn't take (`405`), a body over the limit (`413`) or a timeout (`503`). `error_notification(StatusCode::PAYLOAD_TOO_LARGE, "Too large to save", "..")` words the toast of a status, as The Forge tells its writers how large an image may be; an error with a message of its own, such as a policy's denial, keeps its message. The toast of a save that fails on a server error says only that it failed, and under `APP_DEBUG` it also tells the error's message and the file, line and column where it was raised, so that a developer finds it without the log. `without_error_notifications()` turns the toasts off: a failed save then renders the error page, an expired page the framework's `419`, and a refused request Inertia's dialog.

Each page shows breadcrumbs in the bar above it, as a list whose last crumb is the current page, and a phone shows a link back to the first of them instead (see [Layout](#layout)). An edit page's record crumb leads to the record's View page when the user may view it, and a lone crumb that only repeats the heading is left out. `without_breadcrumbs()` leaves them all out.

## The dashboard

The dashboard is the panel's home page: widgets in a grid, which may read filters of their own. A type that implements `Dashboard` lists them, and the panel shows it with `.dashboard::<AdminDashboard>()`; without one, the home page links to the panel's pages. The filters are a struct that derives `halogen::Input`, as an action's input does:

```rust
use laravel::time::civil;
use serde::{Deserialize, Serialize};

/// The days that the dashboard's charts count, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today, unless set.
    pub to: Option<civil::Date>,
}
# fn main() {}
```

The dashboard lays out a form of them, and lists its widgets:

```rust
# use app::*;
use std::time::Duration;

use halogen::Dashboard;
use halogen::form::{DatePicker, Form, Grid};
use halogen::widgets::Widgets;
use laravel::time::ToSpan;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::widgets::{AudienceOverview, NewSubscribers, PendingComments, WriterFees};
use crate::models::{PostPolicy, SubscriberPolicy, User};

pub struct AdminDashboard;

impl Dashboard for AdminDashboard {
    type User = User;
    type Filters = DashboardFilters;

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components((Grid::new().columns(2).schema((
            DatePicker::new(DashboardFilters::from).label("From"),
            DatePicker::new(DashboardFilters::to).label("To").after_or_equal(DashboardFilters::from),
        )),))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            // The morning's figures show with the page, rather than right after it.
            .add_with::<AudienceOverview>(|widget| widget.eager().column_span_full())
            .add_with::<WriterFees>(|widget| widget.can_view(PostPolicy::view_fee))
            // Counting the subscribers by day is expensive, and changes slowly.
            .add_with::<NewSubscribers>(|widget| {
                widget.can_view(SubscriberPolicy::view_any).cache(10.minutes(), 1.hour())
            })
            // New comments arrive while the moderators work through the queue.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)))
    }
}
# fn main() {}
```

The widgets are The Forge's own, and each one's `Widget::Filters` is `DashboardFilters`, so it reads the days they name. `const TITLE` replaces the dashboard's heading, "Dashboard", and `fn columns()` the grid's columns, two from the `md` breakpoint up.

### Dashboard filters

The filters' form is a schema page's form of the `Filters` struct. The query string carries its values, as `filters[from]`, and every request validates them with the fields' rules, which fill in their defaults, before any widget reads them. A request whose filters are invalid shows their errors, and its widgets read the defaults. A dashboard without filters has `type Filters = ()`.

## Widgets

A widget is a type that implements `Widget`. Its `Content` names what it shows, its `HEADING` and `DESCRIPTION` head it, and its `content` computes it from a `Context`: the user, the dashboard's filters, and on a resource's page, the list's table query or the record's key. `context.scope::<Post>(Post::query())` narrows a query to the user's scope of the posts resource, so a widget counts only what the user may list. `laravel make:halogen-widget PostsOverview` writes a stats overview, or with `--chart` a chart, or with `--table --resource PostResource` a table.

| Content | Shows |
|---|---|
| `StatsOverviewWidget::new([..])` | Figures side by side: each `Stat`, with a `description`, a `description_icon`, a `color`, a `chart` of a trend, and `money("VND")`. `Stat::count::<Post>()`, `sum`, `avg`, `min` and `max` compute one, over the model's query or `.query(..)`. |
| `ChartWidget::line()`, `bar()`, `area()`, `pie()`, `doughnut()` | A chart of `labels` and `dataset`s, or of a `trend`, which `Trend::count(query, Post::created_at).per(Interval::Day).last(30)` computes. |
| `TableWidget::<CommentResource>::new()` | A resource's table, under its own query string, with `filter`, `default_sort` and `per_page`, authorized by the resource's `view_any`. |
| A struct that implements `CustomWidget` | A component of the application's asset module, which receives the struct as `data` (see [Plugins](plugins.md#custom-fields-columns-and-entries)). |

```rust
# use app::*;
use halogen::Color;
use halogen::widgets::{ChartWidget, Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};
use laravel::time::today;

use crate::models::{Post, Subscriber, User};

/// What the magazine owes its writers for the posts published this month.
pub struct WriterFees;

impl Widget for WriterFees {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    const HEADING: Option<&'static str> = Some("Writer fees this month");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let month = today().first_of_month().at(0, 0, 0, 0).in_tz("UTC")?.timestamp();
        let published = || Post::query().filter(Post::published.eq(true)).filter(Post::published_at.ge(month));
        Ok(StatsOverviewWidget::new([
            Stat::sum(Post::fee).query(published()).label("Fees").await?.money("VND").color(Color::Warning),
            Stat::max(Post::fee).query(published()).label("Highest fee").await?.money("VND"),
        ]))
    }
}

/// The readers who subscribed each day of the last 30.
pub struct NewSubscribers;

impl Widget for NewSubscribers {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("New subscribers");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let days = Trend::count(Subscriber::query(), Subscriber::created_at)
            .per(Interval::Day)
            .last(30)
            .await?;
        Ok(ChartWidget::line().trend("Subscribers", &days))
    }
}
# fn main() {}
```

A page authorizes each widget for the user before it computes anything. Each widget's data is a page prop of its own, which loads right after the page, so a slow widget holds up none of the others, and one that fails shows its failure while the rest of the page renders. `add_with` sets a widget's options:

| Option | Does |
|---|---|
| `can_view(PostPolicy::view_fee)` | Shows the widget only to the users whom the policy method allows: anyone else neither sees it nor receives its data, and its content never runs for them. |
| `eager()` | Sends its data with the page, rather than right after it. |
| `poll(Duration::from_secs(30))` | Reloads its data at that interval while the page is open. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, and until the second, shown while it is computed again in the background. The cache key holds the widget, the filters, the table query or record, and the user. |
| `column_span(2)`, `column_span_full()` | The grid columns it spans. |

A resource lists widgets above and below its list and its record's pages with `header_widgets` and `footer_widgets`, as The Forge's posts list shows the posts published each week.

## Schema pages

A schema page is a page of the panel besides the resources', laid out in Rust, such as the publication's settings. `#[halogen::page]` turns an `impl` block with a `components` function into one, and the panel adds it with `.page::<SettingsPage>()`:

```rust
# use app::*;
use halogen::form::{Form, Section, TextInput, Textarea, Toggle};
use halogen::{ActionResult, Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::navigation::Desk;
use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

/// What the Settings page edits of the publication's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct Settings {
    pub site_name: String,
    pub tagline: Option<String>,
    pub contact_email: String,
    pub comments_enabled_by_default: bool,
    pub structured_data: Option<String>,
}

#[halogen::page(
    policy = AdminPolicy::view_settings,
    navigation_icon = Icon::Settings,
    navigation_group = Desk::Administration
)]
impl SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form.components((
            Section::new("Publication").schema((
                TextInput::new(Settings::site_name).required().max_length(100),
                TextInput::new(Settings::tagline).max_length(255),
                TextInput::new(Settings::contact_email).email().required(),
                Toggle::new(Settings::comments_enabled_by_default).label("Open new posts for comments"),
            )),
            Section::new("Search engines").schema((Textarea::new(Settings::structured_data)
                .label("Structured data")
                .json()
                .rows(6),)),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<Settings> {
        let setting = Setting::current().await?;
        Ok(Settings {
            site_name: setting.site_name,
            tagline: setting.tagline,
            contact_email: setting.contact_email,
            comments_enabled_by_default: setting.comments_enabled_by_default,
            structured_data: setting.structured_data,
        })
    }

    async fn submit(user: &User, settings: Settings) -> laravel::Result<ActionResult> {
        if !AdminPolicy::update_settings(user) {
            return Err(laravel::abort_with(403, "Only editors change the settings."));
        }
        Setting::current()
            .await?
            .update()
            .site_name(settings.site_name)
            .tagline(settings.tagline)
            .contact_email(settings.contact_email)
            .comments_enabled_by_default(settings.comments_enabled_by_default)
            .structured_data(settings.structured_data)
            .await?;
        Ok(ActionResult::none())
    }
}
# fn main() {}
```

The page is at `{panel}/{slug}`, `settings` here, with a sidebar item for the users whom its policy method allows; anyone else gets a `403`. Its functions:

- `components` lays out its form, typed by its data's struct, which derives `halogen::Input`, or `Form<()>` for a page without data.
- `mount(user)`, optional and possibly `async`, gives the data the form starts from; without it, the form starts from the fields' defaults.
- `submit(user, data)`, optional and possibly `async`, receives the data that the fields' rules validated, with the values of the fields that the user may not change taken from `mount`. It returns an [`ActionResult`](actions.md#results-and-notifications): `ActionResult::none()` shows the toast "Saved." and stays on the page, a result with a toast shows that toast instead, and one with a `redirect` leads to that page. A client error, such as `laravel::abort_with(409, "..")`, shows its message as a danger toast and keeps what the user typed. Without `submit`, the page shows its form read-only.
- `header_actions` lists its [page actions](actions.md#page-actions).
- `navigation_badge(user)`, optional and possibly `async`, returns the badge of its sidebar item.

The macro takes `policy` (required), `user`, `slug` and `title`, derived from the type's name without `Page`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation = false` and `max_content_width` (see [Layout](#layout)). `laravel make:halogen-page Settings` writes one.

A page that a form can't express, such as The Forge's calendar of the month's posts and meetups, is a [custom page](plugins.md#custom-pages) in React.

## Database notifications

`database_notifications::<DatabaseNotification>()` gives the panel a bell: a drawer of each user's notifications, which they mark as read or unread, remove, or mark all as read and clear. `laravel halogen:install --notifications` writes the model, marked `#[halogen::database_notification]`, and the migration of its table. A [notification](actions.md#results-and-notifications) then goes to a user's drawer with `send_to_database`:

```rust
# use app::*;
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::PostResource;
use crate::models::{Post, User};

/// Tells `author` that an editor published their post.
pub async fn tell_author(author: &User, post: &Post) -> laravel::Result<()> {
    let url = PostResource::url(ResourcePage::Edit(&post.id))?;
    Notification::new("Published")
        .body(post.title.clone())
        .status(Status::Success)
        .icon(Icon::Send)
        .actions([NotificationAction::new("Open the post").url(url).mark_as_read()])
        .send_to_database(author)
        .await
}
# fn main() {}
```

A notification sent inside a write's transaction is stored only when the write commits. The bell reloads the unread count every 30 seconds, at the interval that `database_notifications_polling_interval` sets, or only with each page after `without_database_notifications_polling()`. Queued exports and imports notify their user this way, with a link to the file. [Testing](testing.md#database-notifications) shows how to assert on notifications.

## Reference

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Lets in the users whom the policy method allows. |
| `path("/backoffice")` | Mounts the panel somewhere other than `/admin`. |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest` | [Branding](#branding-and-theme). |
| `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode` | The [theme](#branding-and-theme). |
| `theme` | Loads the application's [custom theme](#custom-theme). |
| `icons` | Replaces the panel's own [icons](#icons). |
| `navigation_groups`, `navigation_item`, `sidebar`, `user_menu_items`, `user_menu_position`, `without_user_menu`, `user_name`, `user_avatar` | [Navigation](#navigation). |
| `max_content_width`, `simple_page_max_content_width` | The [layout](#layout). |
| `translations`, `locale`, `locale_using`, `catalog` | [Languages](#languages). |
| `timezone`, `timezone_using` | [Time zones](#time-zones). |
| `without_login`, `login_rate_limit`, `password_reset`, `email_verification`, `profile` | [Authentication pages](#authentication-pages). |
| `database_transactions`, `unsaved_changes_alerts`, `middleware`, `auth_middleware`, `content_security_policy`, `without_history_encryption`, `max_pending_upload_bytes`, `files_disk`, `allow_public_files_disk` | [Requests and writes](#requests-and-writes). |
| `error_notification`, `without_error_notifications`, `without_breadcrumbs` | [Errors and breadcrumbs](#errors-and-breadcrumbs). |
| `dashboard` | The [dashboard](#the-dashboard). |
| `resource::<PostResource>()` | Adds a [resource](resources.md), in the order the sidebar lists them. |
| `page`, `custom_page` | Adds a [schema page](#schema-pages) or a [custom page](plugins.md#custom-pages). |
| `database_notifications`, `database_notifications_polling_interval`, `without_database_notifications_polling` | [Database notifications](#database-notifications). |
| `asset_module`, `render_hook`, `plugin::<Redirects>()` | Loads an [asset module](plugins.md#asset-modules), renders a component in a [render hook](plugins.md#render-hooks), and registers a [plugin](plugins.md#writing-a-plugin). |
| `readiness_route` | Answers a deploy's [readiness probe](deployment.md#checking-a-release) with the checks of `halogen:doctor`. |

The panel checks its resources and pages when the application boots, and fails the boot with a list of every problem rather than serve a panel that would misbehave (see [the boot check](testing.md#the-boot-check)).
