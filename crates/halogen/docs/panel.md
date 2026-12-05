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

A panel is a Laravel for Rust service provider. It mounts its pages, its login page and its assets under one path, `/admin` unless set, behind a middleware stack of its own: cookies, the session, CSRF protection, the locale, Inertia and a strict Content Security Policy. `halogen:install` writes the panel in `src/admin/mod.rs` and registers it in `src/app.rs` with `providers.add(admin::panel())`. The panel never goes in the application's `web` routes (see [Installation](installation.md)).

`Panel<User>` is typed by the application's user model, which logs in through the session guard with the model's login field and password. `Panel::new` takes the rule of who may use the panel: a policy method that takes the user and no record, such as `AdminPolicy::view_panel`. The panel asks it on every request of a logged-in user, so a user who loses access is out on their next click. `halogen::any_user` lets in every logged-in user. It is meant for development, and [`halogen:doctor`](deployment.md#checking-a-release) flags it in any other environment.

## The Forge's panel

The reference application, The Forge, is a software magazine whose staff run its newsroom, events and audience in one panel. Here it is with three of its ten resources, and without the Vietnamese messages that [Languages](#languages) adds:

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

/// The Forge's panel. It takes the magazine's name, "The Forge", from `APP_NAME`.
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
            NavigationGroup::new(Desk::Newsroom).icon(Icon::Newspaper).collapsible(),
            NavigationGroup::new(Desk::Events).icon(Icon::CalendarDays).collapsible(),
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
        .max_pending_upload_bytes(64 * 1024 * 1024)
        .content_security_policy(|csp| csp.report_to_panel())
        .files_disk("local")
        .readiness_route()
}
# fn main() {}
```

The panel builds each resource, page, dashboard and plugin from its type, as in `.resource::<PostResource>()` and `.plugin::<Redirects>()`. The values that differ between deployments take a `&'static str` or an owned `String`, so they can come from the configuration or the environment: the path, the brand name, the URLs of the logos, fonts and theme, the locale and the time zone, the labels and URLs of navigation and user menu items, the sidebar's widths and an asset module's URL.

The sections below take the options in the order of the page a user sees, from its look to its content, and [the reference](#reference) lists every one.

## Branding and theme

The panel's name shows in the sidebar and ends every page's title. It is the application's name, `APP_NAME`, which the panel reads from the configuration as it registers, unless `brand_name` sets another; The Forge names itself in its `.env`. Without a logo, the sidebar and the login page show the name beside a monogram of its initials.

- `brand_logo("/logo.svg")` shows a logo in place of the name, in the sidebar and on the login page, and the name stays its text alternative. `dark_mode_brand_logo` gives dark mode a logo of its own, and `brand_logo_height` sets the height of both, `1.5rem` unless set.
- `brand_logo_collapsed("/logo-mark.svg")` shows a smaller mark when the [sidebar](#navigation) is collapsed to its icons, where the monogram shows otherwise.
- `favicon` sets the icon of the panel's browser tabs, and `touch_icon("/apple-touch-icon.png")` the icon that a phone shows on its home screen, a 180 px square.
- `theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))` colors the browser's chrome around the page, such as a phone's status bar, in the theme that the page shows.
- `manifest()` serves a web app manifest at `{panel}/manifest.webmanifest`, made of the brand name, the panel's path, the touch icon and the theme color, so the panel installs as an app of its own.

### Precision

Halogen's look is the Precision design system: graphite surfaces, one cobalt accent, Inter for text and JetBrains Mono for code, compact controls that grow to 44 px on a touch screen, and motion that stops when the system asks for reduced motion. Every color, surface, line, font, radius, shadow, duration and density is a CSS variable of Halogen's stylesheet, in light and dark mode. Every text color reads at 4.5:1 against what it sits on, and every control's boundary and focus ring at 3:1, in both modes. A [custom theme](#custom-theme) may override any of the variables.

### Brand colors

`colors(Colors::new().primary("#1447e6"))` replaces Precision's accent with a brand color, which is any opaque CSS color: a hex such as `#1447e6`, a name such as `royalblue`, or a function such as `rgb(20 71 230)`, `hsl(225 84% 49%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0 1 0)`. A color outside sRGB keeps its lightness and hue and loses chroma until it fits.

From the one color, the panel derives every shade it needs, in light and dark mode: the solid of buttons, switches and selections; white or near-black text on that solid; its hover; the subtle background of badges and callouts; and its text on a page. Each shade keeps the brand's hue and chroma, starts at the lightness of Precision's own and moves lighter or darker until its text reads at 4.5:1 on Precision's surfaces. The primary color also gives the focus ring and the charts' first color, at 3:1. The Forge derives its accent from the blue of the anvil in its logo.

`success`, `warning`, `info` and `danger` replace the other colors that `halogen::Color` names in the same way, and `gray` replaces the neutral of gray badges, switches and buttons. The page's surfaces and text stay Precision's graphite. A translucent color, or text that isn't a CSS color, panics as the panel is built, so a typo fails the boot.

### Fonts

Halogen serves Inter and JetBrains Mono itself, as files under `/vendor/halogen/assets/`, from a stylesheet of their own that every page links before its main stylesheet. `font(Font::new("Lexend").url("/fonts/lexend.css"))` sets the panel's text in another family, `mono_font` its code and slugs, and `serif_font` the theme's serif, the system's unless set. The panel's Content Security Policy loads fonts and stylesheets from its own origin only, so the application serves the font's `@font-face` stylesheet and its files itself, such as a Fontsource package's. A font that the system has, or whose `@font-face` rules the custom theme holds, needs no URL. A family that is empty or holds a quote, a backslash, `;`, `{`, `}`, `<` or `>` panics as the panel is built.

### Light and dark

The user menu offers the light, dark and system themes. The choice lives in an `appearance` cookie, which the panel reads to render each page in its theme from the first paint, with no script in `<head>`. The system theme follows the browser's client hint. A browser that sends none, as Safari and Firefox don't, gets the color scheme that the bundle found on an earlier page, so only a first visit may paint light before it turns dark.

`default_theme_mode(ThemeMode::Dark)` sets the theme of a user who hasn't chosen one, the system's unless set. `without_theme_switcher()` leaves the choice out of the user menu, so every page shows the default theme. `without_dark_mode()` shows every page light and `force_dark_mode()` every page dark, both without the choice.

## Custom theme

Halogen's stylesheet holds the Tailwind utilities that Halogen's own components use, and no others. The application's components, the custom fields, columns, entries, widgets and pages of its [asset module](plugins.md#asset-modules), style themselves with Tailwind utilities too, and those need a stylesheet that has them. A custom theme is that stylesheet: Tailwind compiles Halogen's stylesheet and the application's components together, in one pass, and the panel loads the result in place of Halogen's own.

`laravel make:halogen-theme` writes the theme's entry, `resources/css/halogen/theme.css`, and adds `.theme("/build/halogen/theme.css")` to the panel:

```css
@import '@halogenhq/react/app.css';

/* Your components, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
```

`@halogenhq/react/app.css` is Halogen's whole stylesheet: Tailwind itself, the Precision tokens, the preset that maps them to utilities, and Halogen's components as a source, which Tailwind finds wherever npm installs the package. The `@source` adds the application's components, those under `resources/js/halogen` as the generators write them. Install the package and Tailwind's CLI, then build the theme into the public directory, once for each deploy or with `--watch` while you work:

```sh
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The application's classes read the same variables as Halogen's: `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` follow light and dark mode, the `colors` and the fonts, and the `dark:` variant follows the panel's theme. Because one compile holds every utility, Tailwind orders them all as it does in any stylesheet, and a plain class of the application's component never outranks a variant of Halogen's, such as the thicker border of a checked radio. Two compiles loaded side by side would put the second one's utilities later in the cascade, which is why the theme replaces Halogen's stylesheet rather than adding to it.

The theme holds the classes of Halogen's components, so rebuild it when you update Halogen, as well as when your components change. The page loads it at its content hash, as `?id=`, which joins the panel's Inertia version, so a deploy that changes the theme reloads the pages that browsers have open. The panel fails to boot when the URL isn't a path of the public directory, or when the file isn't there as the server starts. Halogen's fonts stay in their own stylesheet beside the theme.

Below its import, the theme may override any token under `:root` and `.dark`, such as `--radius` or `--card`. The panel's `colors` and fonts apply after the theme, so they win over its values for the same tokens.

The Forge's theme compiles the utilities of its Calendar page and its next meetup widget, such as the month grid's fixed layout and its days' height, which no component of Halogen's uses. Its components are plain ES modules in `public/build/halogen`, and `npm run build:theme` rebuilds the theme from them.

### UI primitives

`@halogenhq/react` exports the components that the panel draws with, shadcn/ui's on Base UI in the Precision tokens, with their parts: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip` and `Icon`. The page's import map gives an asset module the panel's own copy of the package, so the application's components look like the panel's in both modes and in its accent, without a copy of shadcn/ui. Their classes are Halogen's, so they render styled with or without a custom theme. The Forge's Calendar sits on a `Card` and marks each event's kind with a `Badge`.

### CSS hooks

The panel marks its main parts with attributes that keep their names and places from release to release, so a theme can restyle them without depending on Halogen's markup:

| Attribute | Marks |
|---|---|
| `data-halogen-layout` | The layout's root, around the sidebar and the page. |
| `data-halogen-navigation` | The sidebar's navigation. |
| `data-halogen-page-header` | A page's heading and its header actions. |
| `data-halogen-table` | A table with its tabs, search, filters and pagination: a resource's list, a relation manager's or a table widget's. |
| `data-halogen-form` | A form's grid of fields. |

```css
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

## Icons

The panel shows lucide's icons, which `halogen::Icon` names, such as `Icon::Newspaper`. `icons([(IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil"))])` replaces an icon that the panel shows of its own, named by the place it shows in, with another lucide icon or with one that the application's asset module draws. The Forge leads its sidebar home under the anvil of its logo.

| `IconAlias` | Place |
|---|---|
| `DashboardNavigationItem` | The dashboard's item in the sidebar. |
| `SidebarGroupCollapseButton` | The chevron of a collapsible group of the sidebar. |
| `TopbarOpenDatabaseNotificationsButton` | The bell of the [database notifications](#database-notifications). |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | The user menu's theme choices. |
| `UserMenuLogoutButton` | The user menu's logout. |
| `TablesSearchField`, `TablesFiltersTriggerButton` | A table's search field, and the button that opens its filters. |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | The built-in [actions](actions.md), on a record and on the selected records. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | A [relation manager](resources.md#relation-managers)'s actions. |

`Icon::custom("forge-anvil")` names an icon that the asset module registers with `registerHalogenIcon`: a React component that draws an SVG and passes on the props it receives, such as the `className` that sizes it. A custom icon goes wherever a lucide icon goes: a place in the table above, a navigation item or group, an action, a column or an entry. Its name is kebab-case, which a `const` checks as it compiles and any other call as it runs. An icon that no module registers leaves an empty space of an icon's size, and registering a name twice throws.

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

### The sidebar

The sidebar starts with the dashboard, followed by every resource and page in the order the panel registers them, sorted into the groups that their `navigation_group` names. Groups are values of a type that the application owns, usually an enum that derives `halogen::HasLabel`; The Forge's groups are its desks, from `Desk::Newsroom` to `Desk::Administration`. A misspelt group is a compile error rather than a stray heading.

`navigation_groups([..])` declares the groups in the order they appear, each a `NavigationGroup` with an optional `icon`. A group marked `collapsible()` folds under its heading, `collapsed()` starts it folded, and each user's browser remembers what they folded. When a group has an icon, its heading shows it and its items show none. A group that a resource names but `navigation_groups` doesn't declare appears after the declared ones, without an icon. Inside a group, the items with a `navigation_sort` lead, in ascending order. `navigation = false` keeps a resource or page out of the sidebar while its URLs keep working.

`navigation_item(NavigationItem::new("Analytics").url(..))` adds a link that is neither a resource nor a page, with an `icon`, a `group`, a `sort` and `open_url_in_new_tab()`. `visible(AdminPolicy::view_analytics)` shows it only to the users whom that policy method allows. `url_using(|user| ..)` computes the URL for each user or from a typed target, as The Forge's "New post" item points at `PostResource::url(ResourcePage::Create)`. An item with no URL fails the boot.

Badges count what waits behind an item: a resource's [navigation badge](resources.md#labels-urls-and-navigation), a schema page's `navigation_badge` and an item's `badge(|user| async ..)`. They load after the page, so a slow count never holds it up, and `Badge::tooltip` says what a badge counts.

The sidebar is a navigation landmark, and its link to the current page is marked as such. The toggle in the bar above the page, or `Ctrl`/`⌘`+`B`, narrows it to a rail of icons, which it stays on the user's next visits. On the rail, a group with an icon turns into one menu of its items, a badge shrinks to a dot, and `brand_logo_collapsed` stands in for the logo. `sidebar(Sidebar::new()..)` changes this: `fully_collapsible()` hides the sidebar entirely rather than narrowing it, `without_collapsing()` keeps it open with no toggle, `width(..)` and `collapsed_width(..)` take CSS lengths, and `breakpoint(..)` sets the window width below which it opens over the page (see [Layout](#layout)).

### The user menu

The user menu, at the foot of the sidebar, carries the user's name and avatar, the theme choice and the logout. `user_name` replaces the model's `name` there, and `user_avatar` gives the URL of an image to show in place of the user's initials. `user_menu_position(UserMenuPosition::Topbar)` moves the menu into the bar above the page, and `without_user_menu()` removes it.

`user_menu_items([..])` adds a group of items above the theme choice; each call adds one group, set apart from the others by a divider. An item is a link, with an `icon`, a `color`, `open_url_in_new_tab()` and a `visible` of its own, or a typed `UserMenuAction` added with `MenuItem::action::<ClearMyDrafts>()`. An action runs for the user at `{panel}/user-menu/actions/{name}`, after its confirmation or its modal if it has one (see [User menu actions](actions.md#user-menu-actions)); The Forge's writers clear their drafts with one when they start their pitches over. A [profile](#authentication-pages) page leads the menu under its navigation label, and the theme choice and the logout are worded by the [translations](#languages).

## Layout

The page's content keeps to the middle of a wide window, under a bar that spans all of it. `max_content_width` sets how wide the content may grow, with a `halogen::Width` from `Width::Small` (24rem) up to `Width::SevenExtraLarge` (80rem, 1280 px), the default, or `Width::Full` for no bound; [modals](actions.md#modals-and-input) take their width from the same scale. Pages override it for themselves: a resource with `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument to `#[halogen::page]`, and a [custom page](plugins.md#custom-pages) with `const MAX_CONTENT_WIDTH`. The Forge widens its posts and meetups, the lists with the most columns, and its month calendar to the full window. `simple_page_max_content_width` does the same for the login, password reset and email verification pages, `Width::Small` unless set.

The layout adapts from a desktop down to a phone:

- Below the `lg` breakpoint (1024 px), the sidebar leaves the page and opens over it from its toggle, with a close button, so a tablet held upright gives the page the full width. `sidebar(Sidebar::new().breakpoint(Breakpoint::Md))` moves that point, with `halogen::table::Breakpoint`, whether or not the sidebar collapses.
- The bar above the page stays at the top as the page scrolls, and a table wider than the window scrolls sideways inside its own box.
- A heading too long for its line wraps, and the header actions move below it when they don't fit beside it. The [breadcrumbs](#errors-and-breadcrumbs) cut off with an ellipsis rather than wrap.
- Below `sm` (640 px), the breadcrumbs give way to one link back to the first crumb that leads somewhere, such as "Back to Posts". A page header with three or more actions keeps the first as a button and gathers the rest into one menu, and dialogs rise from the bottom of the screen as sheets.

The first paint doesn't wait for the panel's script. The page's HTML holds a frame of the layout, drawn from what the server already sends: the sidebar with the panel's name and the navigation that the user may see, the bar, and placeholders where the page will be, or a card on the login pages. On a slow connection the frame shows while the script loads, and the page takes its place once the script runs.

## Languages

Halogen's interface speaks English from its `en` catalog, [`resources/lang/en.json`](../resources/lang/en.json). `translations(locale, json)` teaches it another locale, or with `en` rewords some of the English messages. The JSON maps catalog keys to messages, as in `{ "resources.created": "Đã tạo." }`. A key that the JSON leaves out falls back to English, and a key that the catalog doesn't have, such as a misspelt one, fails the boot. Plural messages take one key per CLDR category (`key.one`, `key.other`, …), and the `layout.direction` message, `ltr` or `rtl`, sets `<html dir>`. The Forge loads its Vietnamese with `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))`.

`locale("vi")` sets the panel's locale, `en` unless set, which needs messages from Halogen or from `translations`. `locale_using(|request, user| ..)` chooses a locale per request, from the user's settings, the `Accept-Language` header or anything else the request carries. When it returns `None`, or a locale without messages, the request falls back to the panel's locale. A regional tag uses its language's messages when it has none of its own, so `vi-VN` reads `vi`. The Forge serves each staff member in the language they chose and a guest in the browser's first language.

Halogen's catalog covers Halogen's words; the labels in the application's builders are the application's. A label given as text, as `label("Starts")`, reads the same in every locale. An application in several languages keeps its words in a catalog of its own: an enum that derives `Catalog`, with one variant per key and each locale's messages as a flat JSON object, the format of Halogen's own catalogs. A variant's key is its name in snake case unless `#[key("..")]` names it. Builders take a variant wherever they take a label, so the compiler checks every key, and the panel renders the message in the request's locale, falling back to `en`:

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

The messages usually live in files, as `en = include_str!("../lang/newsroom/en.json")`. `.catalog::<Newsroom>()` registers the catalog, and the boot then checks it against the panel's locales, `en` and those that `translations` adds: it fails when a locale has no messages in the catalog, when a locale misses a key's message, and when the messages hold a key that the enum doesn't declare, as a misspelt one.

Fields, columns, filters, table tabs, entries, export columns and actions all take a catalog key as their label. The application's own code reaches the same messages through a key's `Display` or its `message()`, in the request's locale, as a `HasLabel` enum's labels can, and `message_with(&[("count", &3)])` fills in `:name` placeholders as well. The labels that macros and pages take as constants, such as a resource's `model_label` or a custom page's `TITLE`, stay as written.

## Time zones

Every date and time that the panel shows or reads is in the panel's time zone, whatever the browser's: its date and time columns and entries, the pickers of instants, the days that date filters compare, and the timestamps that exports write. `timezone("Asia/Ho_Chi_Minh")` sets the zone by its IANA name, UTC unless set, as laravel-rust's clock keeps; a name outside the zone database fails the boot. `timezone_using(|user| ..)` gives each logged-in user a zone of their own, such as one from their settings, and a user without one, or with a name outside the database, gets the panel's, as guests do. The Forge runs on Hanoi time, and a staff member who works elsewhere reads times in the zone that an admin sets for them on the Staff form.

A picker of an instant reads what the user types as a time of the zone, shows the zone beside the input and sends the instant in UTC; its `min_date` and `max_date` are days of the zone. `DateTimePicker::timezone` pins one picker to a zone of its own, as The Forge's meetups are always set in Hanoi time, wherever the organiser is (see [Dates and times](fields.md#dates-and-times)). A date alone, from a `civil::Date` column, and a wall time, from a `civil::DateTime` column, belong to no zone and read the same everywhere. Exports write instants in ISO 8601 with the zone's offset, as `2026-03-05T03:00:00+07:00`, and a queued export writes in the zone of the request that queued it.

The application's code asks for the request's zone with `halogen::i18n::timezone()`, which is how The Forge's Calendar puts each post and meetup on the right day for the user. Its React components get the zone from `useTimeZone()` and hand it to `formatDate`, so a moment reads as it does in the panel's own columns (see [Asset modules](plugins.md#asset-modules)).

## Authentication pages

Guests meet the panel at its own login page, `{panel}/login`. A user whom the panel's access rule refuses gets the same answer as a wrong password, so the page never tells who has an account, and failed attempts are throttled for each login and for each IP address (see [Security](security.md#panel-access)). The other pages of the account each take one call:

- `login_rate_limit(Limit::per_minute(10))` raises or lowers the throttle of one IP address's failed logins, whatever logins they try, from its five a minute.
- `without_login()` leaves the panel without a login page: guests go to the application's own, the handler marked `#[laravel::auth::page(login)]`.
- `password_reset()` puts a "Forgot password?" link under the login form. The user asks at `{panel}/forgot-password`, which answers every address alike, and receives laravel-rust's `ResetPasswordEmail` with a link to `{panel}/reset-password/{token}`. The queue sends the email, so a worker must run. The link works once, within 60 minutes, and the reset ends the user's other sessions.
- `email_verification()` holds a user whose email address isn't verified at `{panel}/verify-email` until it is, with a button that sends another link. The user model derives `MustVerifyEmail`, and the link opens the application's page marked `#[laravel::auth::page(verify_email)]`, which sends the user back to the panel.
- `profile::<ProfilePage>()` gives users a [schema page](#schema-pages) of their own record, which leads the user menu. Below the form, they change their password by typing the current one, which ends their other sessions. With `email_verification()`, saving an email address that isn't verified sends a link to it straight away. `laravel make:halogen-page Profile --profile` writes the page.

## Requests and writes

These options govern how the panel handles each request and each write:

- `database_transactions()` wraps every write in a database transaction: the policy check, the validation, the resource's hooks, the relationship syncs and the `at_dispatch` listeners of its write events, so a failure in any of them rolls the write back (see [Resources](resources.md#transactions-and-write-events)).
- `unsaved_changes_alerts()` asks the user to confirm before they leave a create or edit form with changes they haven't saved, whether by a link, by closing the tab or by reloading it.
- `middleware(..)` runs the application's middleware on every route of the panel, its login page included, after Halogen's own stack, so it can read the request's CSP nonce. `auth_middleware(..)` runs it only on the routes of logged-in users. The Forge uses the pair to have browsers revalidate every page of the panel and never store a page of a logged-in user.
- `content_security_policy(|csp| ..)` adjusts the panel's strict Content Security Policy, such as `csp.add(Directive::ImgSrc, ["https://cdn.example.com"])` for a CDN of avatars or `csp.report_to_panel()`, which logs what the policy refuses, as The Forge does (see [Security](security.md#content-security-policy)).
- `without_history_encryption()` leaves the pages that the browser keeps in its history unencrypted, which a panel served over plain HTTP needs (see [Security](security.md#history-encryption)).
- `max_pending_upload_bytes(64 * 1024 * 1024)` bounds how many bytes of uploads one user may leave waiting for a save (see [Security](security.md#file-uploads-and-rich-editor-attachments)).
- `files_disk("local")` names the private disk that holds the panel's own files, the uploads that wait for a save and the files of exports and imports, in place of the default disk. `allow_public_files_disk()` accepts a public one (see [Security](security.md#exports-and-imports)).
- `path("/backoffice")` serves the panel under another path than `/admin`.

## Errors and breadcrumbs

When a page fails for a user whom the panel lets in, such as a record that doesn't exist (`404`) or an edit page that the policy refuses (`403`), the error renders inside the panel's layout. The sidebar stays, breadcrumbs lead to the sidebar item that the URL belongs to, and the page shows a message for the status, or the policy's own message for a `403`, with links back and to the dashboard. Anyone else sees a standalone error page, which offers a guest the login.

Writes report their outcome in toasts, which stack at the foot of the window, and at its right edge from `sm` up. A toast shows its status's icon, a title, a body, its actions and a close button. A save that fails stays on its form with a toast in place of an error page, and so does a request that the server refuses before the panel sees it, which Inertia would show in a dialog of its own: a method that the route doesn't take (`405`), a body over the limit (`413`) or a timeout (`503`).

`error_notification(StatusCode::PAYLOAD_TOO_LARGE, "Too large to save", "..")` gives a status's toast the application's own words, as The Forge tells its writers how large a photo may be. An error that carries a message for the user, such as a policy's refusal, keeps that message. A server error's toast says only that the save failed, unless `APP_DEBUG` is on: then it adds the error's message and the file, line and column it came from, so a developer needs no log to find it. `without_error_notifications()` turns the toasts off, and the failures render as they would without them: a failed save as the error page, an expired page as the framework's `419`, and a refused request in Inertia's dialog.

The bar above each page holds its breadcrumbs, a list that ends with the current page; on a phone, a link back to the first crumb takes their place (see [Layout](#layout)). On an edit page, the record's crumb leads to its View page when the user may view it, and a single crumb that would only repeat the heading is left out. `without_breadcrumbs()` removes them from every page.

## The dashboard

The panel's home page is its dashboard: a grid of [widgets](#widgets), optionally above a form of filters that the widgets read. A panel without a dashboard shows links to its pages there. The dashboard is a type that implements `Dashboard`, which `.dashboard::<AdminDashboard>()` registers. Its filters are a struct that derives `halogen::Input`, like an action's input; The Forge's narrow its charts to a range of days:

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

`Dashboard::filters` lays out their form, and `Dashboard::widgets` lists the widgets in the order they show:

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

A widget that declares `type Filters = DashboardFilters` reads the days that the form names; one with `()` ignores them. `const TITLE` gives the dashboard a heading other than "Dashboard", and `fn columns()` lays the grid out in other than two columns from the `md` breakpoint up.

### Dashboard filters

The filters' form is built as a schema page's form is, over the `Filters` struct, and its values travel in the query string, as `filters[from]`, so a filtered dashboard is a link to share. Before any widget runs, each request validates the values with the fields' rules, which also fill in the defaults. Invalid filters show their errors on the form, and the widgets read the defaults instead. A dashboard without filters declares `type Filters = ()`.

## Widgets

A widget is a type that implements `Widget`. `HEADING` and `DESCRIPTION` title it, `Content` is the kind of thing it shows, and `content` computes that from a `Context`, which holds the user, the dashboard's filters, and on a resource's page, the list's table query or the record's key. A widget counts only what its user may see: `context.scope::<Post>(Post::query())` narrows a query to the records that the user may list on the posts resource. `laravel make:halogen-widget PostsOverview` writes a stats overview, `--chart` a chart instead, and `--table --resource PostResource` a table.

| Content | Shows |
|---|---|
| `StatsOverviewWidget::new([..])` | Figures side by side: each a `Stat`, with a `description`, a `description_icon`, a `color`, a `chart` of a trend, and `money("VND")`. `Stat::count::<Post>()`, `sum`, `avg`, `min` and `max` compute one, over the model's query or `.query(..)`. |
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

Every widget is authorized for the user before any of its queries runs. Its data arrives as a page prop of its own, requested right after the page renders, so a slow widget delays none of the others and a failing one shows its error in its own place. `add` lists a widget as it is, and `add_with` sets its options:

| Option | Does |
|---|---|
| `can_view(PostPolicy::view_fee)` | Shows the widget only to the users whom the policy method allows. Anyone else neither sees it nor receives its data, and its content never runs for them. |
| `eager()` | Sends its data with the page, rather than right after it. |
| `poll(Duration::from_secs(30))` | Reloads its data at that interval while the page is open. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, and until the second, shown while it is computed again in the background. The cache key holds the widget, the filters, the table query or record, and the user. |
| `column_span(2)`, `column_span_full()` | The grid columns it spans. |

Widgets also sit on a resource's pages: `header_widgets` lists those above its list and its record's pages, and `footer_widgets` those below. The Forge's posts list opens with a chart of the posts published each week.

## Schema pages

A schema page is a page of the panel that belongs to no resource, laid out in Rust with the same fields and layouts as a resource's form. The Forge's Settings page edits the magazine's settings. `#[halogen::page]` makes a page of an `impl` block with a `components` function, and `.page::<SettingsPage>()` registers it:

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

The page answers at `{panel}/{slug}`, here `{panel}/settings`. Users whom its policy method allows see it in the sidebar, and anyone else who opens it gets a `403`. The `impl` block may define:

- `components`, the only required function, lays out the form over the page's data, a struct that derives `halogen::Input`, or over `()` for a page that has none.
- `mount(user)`, sync or `async`, loads the data that the form opens with. Without it, the form opens with the fields' defaults.
- `submit(user, data)`, sync or `async`, receives the data once the fields' rules pass, with the fields that the user may not change holding their values from `mount`. It returns an [`ActionResult`](actions.md#results-and-notifications): `ActionResult::none()` stays on the page with the toast "Saved.", a result with a toast of its own shows that one, and a result with a `redirect` goes there. A client error, such as `laravel::abort_with(409, "..")`, shows its message in a danger toast and keeps what the user typed. A page without `submit` shows its form read-only.
- `header_actions` lists the [page actions](actions.md#page-actions) beside its heading.
- `navigation_badge(user)`, sync or `async`, gives its sidebar item a badge.

The macro requires `policy`, and takes `user`, `slug`, `title`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation = false` and `max_content_width` (see [Layout](#layout)). Unless set, the slug and the title come from the type's name without `Page`. `laravel make:halogen-page Settings` writes a schema page.

A page that a form can't express, such as The Forge's calendar of the month's posts and meetups, is a [custom page](plugins.md#custom-pages) that the application renders in React.

## Database notifications

Database notifications are messages that wait for a user until they read them, such as the news that an editor published their post. `database_notifications::<DatabaseNotification>()` stores them in a table of the application and puts a bell with the unread count in the bar above the page. The bell opens a drawer where users mark each notification as read or unread, remove it, or mark all as read and clear them. `laravel halogen:install --notifications` writes the model, marked `#[halogen::database_notification]`, and its table's migration. `send_to_database` then delivers any [notification](actions.md#results-and-notifications) to a user's drawer:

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

A notification sent from inside a write's transaction is stored only if the write commits. The bell refreshes its count every 30 seconds; `database_notifications_polling_interval` sets another interval, and `without_database_notifications_polling()` refreshes it only as pages load. Queued exports and imports tell their user they are done the same way, with a link to the file. [Testing](testing.md#database-notifications) shows how to assert on the notifications a test sends.

## Reference

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Lets in the users whom the policy method allows. |
| `path("/backoffice")` | Mounts the panel somewhere other than `/admin`. |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest` | [Branding](#branding-and-theme). |
| `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode` | The [theme](#branding-and-theme): brand colors, fonts, and light and dark mode. |
| `theme` | Loads the application's [custom theme](#custom-theme) in place of Halogen's stylesheet. |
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
| `readiness_route` | Answers a deploy's [readiness probe](deployment.md#checking-a-release) at `{panel}/ready` with the checks of `halogen:doctor`. |

The panel checks its resources, pages, theme, catalogs and plugins when the application boots, and fails the boot with a list of every problem rather than serve a panel that would misbehave (see [the boot check](testing.md#the-boot-check)).
