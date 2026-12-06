# Panel configuration

- [Introduction](#introduction)
- [The Forge's panel](#the-forges-panel)
- [The renderer](#the-renderer)
- [Authentication pages](#authentication-pages)
- [Branding and theme](#branding-and-theme)
- [Custom theme](#custom-theme)
- [Icons](#icons)
- [Navigation](#navigation)
- [Layout](#layout)
- [Command palette](#command-palette)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Errors and breadcrumbs](#errors-and-breadcrumbs)
- [Drafts and network failures](#drafts-and-network-failures)
- [Languages](#languages)
- [Time zones](#time-zones)
- [Requests and writes](#requests-and-writes)
- [The dashboard](#the-dashboard)
- [Widgets](#widgets)
- [Schema pages](#schema-pages)
- [Database notifications](#database-notifications)
- [Reference](#reference)

## Introduction

A panel is a Laravel for Rust service provider. It mounts its pages, its login page and its renderer's bundle under one path, `/admin` unless set, and serves them through a middleware stack of its own: encrypted cookies, the session, CSRF protection, the request's locale, Inertia and a strict Content Security Policy. None of its routes join the application's `web` routes. [Installation](installation.md) runs `halogen:install`, which writes the panel in `src/admin/mod.rs` and registers it in `src/app.rs` with `providers.add(admin::panel())`.

A panel is typed by the application's user model, as `Panel<User>`, and its users log in through the session guard with the model's login field and password. `Panel::new` takes the rule that decides who may use the panel: a policy method that reads the user alone, with no record, such as `AdminPolicy::view_panel`. The panel asks it on every request of a logged-in user, so a user who loses access is out at their next click. `halogen::any_user` lets in every logged-in user. It exists for development, and [`halogen:doctor`](deployment.md#checking-a-release) reports it in any other environment.

## The Forge's panel

The Forge, the reference application, is a software magazine. Its staff run the newsroom, the events and the audience from one panel, shown here with three of its ten resources and without the Vietnamese messages that [Languages](#languages) loads:

```rust
# use app::*;
use halogen::{
    AssetModule, Colors, HasLabel, Icon, IconAlias, MenuItem, NavigationGroup, NavigationItem, Panel, ResourcePage,
    ThemeColor,
};
use halogen_react::React;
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
        .renderer::<React>()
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
        .asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))
        .theme("/build/halogen/theme.css")
        .plugin::<plugins::Redirects>()
        .max_pending_upload_bytes(64 * 1024 * 1024)
        .content_security_policy(|csp| csp.report_to_panel())
        .files_disk("local")
        .readiness_route()
}
# fn main() {}
```

The panel is one builder chain. Its renderer, resources, pages, dashboard and plugins go in by type, as `.renderer::<React>()`, `.resource::<PostResource>()` and `.plugin::<Redirects>()`, and the panel constructs each of them. A value that can change between deployments takes a `&'static str` or an owned `String`, so it can come from the configuration or the environment: the path, the brand name, the URLs of the logos, fonts, theme and asset modules, the locale and the time zone, the labels and URLs of the navigation and user menu items, and the sidebar's widths.

The sections below follow a user through the panel: the renderer that draws it, logging in, the look of the pages, finding the way around them, working with the keyboard, what happens when something fails, the language and the clock, and then the content. [The reference](#reference) lists every option.

## The renderer

The panel's Rust builders produce a schema, and a [renderer](renderers.md) draws it in the browser. `renderer::<React>()` chooses `halogen-react`, Halogen's renderer, which draws the panel with React and embeds its built bundle in the application's binary. The panel serves the bundle at `/vendor/halogen-react/`: its script, its stylesheet, its fonts and the chunks of its pages, each at its content hash, so the application needs no frontend build and no Node to serve the panel.

The renderer decides how the panel looks and behaves in the browser, and everything on this page is what `halogen-react` draws. It also decides what the application's own frontend code is written against: its [custom theme](#custom-theme) imports the renderer's stylesheet, its [asset modules](plugins.md#asset-modules) are typed by the renderer they are written for, as `AssetModule::new::<React>(..)`, and the generators write the renderer's components. Components written as [custom elements](plugins.md#custom-elements) run on every renderer.

A panel without a renderer, or with a renderer built for another schema version than its `halogen`, refuses to boot, and the boot report says which (see [the boot check](testing.md#the-boot-check)).

## Authentication pages

Guests arrive at the panel's own login page, `{panel}/login`. A user whom the access rule refuses gets the same answer as a wrong password, so the page never reveals who has an account, and failed attempts are throttled per login and per IP address (see [Security](security.md#panel-access)). Each of the other account pages takes one call:

- `login_rate_limit(Limit::per_minute(10))` sets how many failed logins one IP address may make in a minute, whatever logins they try. The limit is five unless set.
- `without_login()` drops the panel's login page and sends guests to the application's own: the handler marked `#[laravel::auth::page(login)]`.
- `password_reset()` puts a "Forgot password?" link under the login form. At `{panel}/forgot-password`, the user asks for a link, and every address gets the same answer. laravel-rust's `ResetPasswordEmail` carries the link to `{panel}/reset-password/{token}`, through the queue, so a worker must be running. The link works once, within 60 minutes, and the reset logs the user out of their other sessions.
- `email_verification()` keeps a user whose email address isn't verified at `{panel}/verify-email`, with a button that sends a fresh link, until they verify it. The user model derives `MustVerifyEmail`. The link opens the application's page marked `#[laravel::auth::page(verify_email)]`, which sends the user back to the panel.
- `profile::<ProfilePage>()` gives each user a [schema page](#schema-pages) of their own record, first in the user menu. Below its form, users change their password by typing the current one, which logs them out of their other sessions. With `email_verification()`, saving an unverified email address sends it a link at once. `laravel make:halogen-page Profile --profile` writes the page.

## Branding and theme

The panel's name heads the sidebar and ends the title of every browser tab, as in "Posts · The Forge". It is the application's name, `APP_NAME`, which the panel reads from the configuration as it registers, unless `brand_name` gives another. The Forge sets its name in its `.env`. Without a logo, the panel shows the name beside a monogram of its initials, in the sidebar and on the login page.

- `brand_logo("/logo.svg")` shows a logo in place of the name, in the sidebar and on the login page, and keeps the name as its text alternative. `dark_mode_brand_logo` gives dark mode a logo of its own, and `brand_logo_height` sets the height of both, `1.5rem` unless set.
- `brand_logo_collapsed("/logo-mark.svg")` is the smaller mark that the [sidebar](#navigation) shows while it is collapsed to its icons, in the monogram's place.
- `favicon` is the icon of the panel's browser tabs, and `touch_icon("/apple-touch-icon.png")` the 180 px square that a phone shows on its home screen.
- `theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))` colors the browser's chrome around the page, such as a phone's status bar, in the mode on screen.
- `manifest()` serves a web app manifest at `{panel}/manifest.webmanifest`, from the brand name, the panel's path, the touch icon and the theme color, so the panel installs as an app of its own.

### Precision

The panel is drawn in Halogen's Precision design system: graphite surfaces, one cobalt accent, Inter for text and JetBrains Mono for code, compact controls that grow to 44 px on a touch screen, and motion that stops when the system asks for reduced motion. Every color, surface, line, font, radius, shadow, duration and density is a CSS variable of Precision's tokens, with one value for light mode and one for dark. The tokens belong to `@halogenhq/core`, so every renderer's stylesheet reads the same ones. In both modes, all text reads at 4.5:1 against its background, and every control's boundary and focus ring at 3:1. A [custom theme](#custom-theme) can override any of these variables.

### Brand colors

`colors(Colors::new().primary("#1447e6"))` replaces Precision's accent with a brand color. Any opaque CSS color works: a hex such as `#1447e6`, a name such as `royalblue`, or a function such as `rgb(20 71 230)`, `hsl(225 84% 49%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0 1 0)`. A color outside sRGB keeps its lightness and hue, and loses chroma until it fits.

From that one color the panel derives every shade it needs, in light and dark mode: the solid of buttons, switches and selections, the white or near-black text on that solid, its hover, the subtle background of badges and callouts, and its text on a page. Each shade has the brand's hue and chroma. It starts at the lightness of Precision's own shade and moves lighter or darker until its text reads at 4.5:1 on Precision's surfaces. The primary color also sets the focus ring and the first color of the charts, at 3:1. The Forge takes its accent from the blue anvil of its logo.

`success`, `warning`, `info` and `danger` replace the matching colors of `halogen::Color` in the same way, and `gray` replaces the neutral of gray badges, switches and buttons. The page's surfaces and text stay Precision's graphite. A translucent color, or text that isn't a CSS color, panics as the panel is built, so a typo stops the boot.

### Fonts

The panel serves Inter and JetBrains Mono itself, as files of its renderer's bundle under `/vendor/halogen-react/assets/`, through the bundle's `fonts.css`, which each page links before its main stylesheet. `font(Font::new("Lexend").url("/fonts/lexend.css"))` sets the panel's text in another family, `mono_font` its code and slugs, and `serif_font` the theme's serif, which is the system's unless set.

The panel's Content Security Policy loads fonts and stylesheets from its own origin only, so the application serves the font's `@font-face` stylesheet and files itself, as a Fontsource package provides them. A font installed on the system, or one whose `@font-face` rules are in the custom theme, needs no URL. A family that is empty or contains a quote, a backslash, `;`, `{`, `}`, `<` or `>` panics as the panel is built.

### Light and dark

The user menu offers the light, dark and system themes. The choice is kept in an `appearance` cookie, and the server renders each page in that theme from the first paint, with no script in `<head>`. The system theme follows the browser's client hint. A browser that sends none, such as Safari or Firefox, gets the color scheme that the renderer detected on an earlier page, so only a first visit can paint light and then turn dark.

`default_theme_mode(ThemeMode::Dark)` sets the theme of users who haven't chosen one, which is the system's unless set. `without_theme_switcher()` takes the choice out of the user menu, so every page shows the default theme. `without_dark_mode()` shows every page light and `force_dark_mode()` every page dark, and both remove the choice too.

## Custom theme

The renderer's stylesheet holds the Tailwind utilities that the renderer's own components use, and no others. The application's components, meaning the custom fields, columns, entries, widgets, render hooks and pages of its [asset modules](plugins.md#asset-modules), are styled with Tailwind utilities as well, so they need a stylesheet that contains theirs. A custom theme is that stylesheet: a single Tailwind compile of the renderer's stylesheet together with the application's components, which the panel loads instead of the renderer's own.

`laravel make:halogen-theme` sets one up from the renderer's template. It writes the entry `resources/css/halogen/theme.css` and adds `.theme("/build/halogen/theme.css")` to the panel. The entry imports the renderer's stylesheet and names the application's components as sources. With `halogen-react`, the stylesheet is `@halogenhq/react/app.css`:

```css
@import '@halogenhq/react/app.css';

/* Your components and custom elements, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
@source '../../../public/halogen';
```

`@halogenhq/react/app.css` is all of the React renderer's stylesheet: Tailwind, the preset and the Precision tokens of `@halogenhq/core`, which map the tokens to utilities, and the renderer's components as a source, which Tailwind finds wherever npm installs the package. Its first line declares the `ui-sdk` cascade layer, in which UI SDK, the library under the renderer's components, puts the little CSS those components need, such as keeping a closed popup hidden. A layer declared first sits under every later one, so every class of Halogen's and of the application wins over UI SDK's CSS. That only holds while the import is the entry's first rule, so keep it there.

The renderer's stylesheet turns off Tailwind's detection of sources, so the theme compiles the utilities of exactly the directories its `@source` lines name. They are the two where the generators write the application's components: `resources/js/halogen` for the renderer's components, which a build bundles into an asset module, and `public/halogen` for the [custom elements](plugins.md#custom-elements), which the panel loads as they are. Tailwind skips a directory that doesn't exist yet, so the theme builds before either holds a component. A component kept elsewhere needs an `@source` line of its own.

Install the renderer's package and Tailwind's CLI, as `make:halogen-theme` prints, then build the theme into the public directory, once per deploy, or with `--watch` while you work:

```sh
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The application's classes read the same variables as the panel's. `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` follow light and dark mode, the `colors` and the fonts, and the `dark:` variant follows the panel's theme. Since one compile holds every utility, Tailwind orders them all as it does in any single stylesheet, and a plain class of an application component never outranks a variant of the renderer's, such as the thicker border of a checked radio. Two compiles loaded side by side would place the second one's utilities later in the cascade, which is why the theme replaces the renderer's stylesheet instead of joining it.

The theme contains the classes of the renderer's components, so rebuild it whenever you update Halogen, as well as whenever your own components change. The page loads it by its content hash, as `?id=`, and the hash is part of the panel's Inertia version, so a deploy that changes the theme reloads the pages open in browsers. The panel fails to boot when the URL isn't a path of the public directory, or when the file is missing as the server starts. The renderer's fonts keep their own stylesheet beside the theme.

Below its import, the theme can override any token under `:root` and `.dark`, such as `--radius` or `--card`. The panel's `colors` and fonts apply after the theme, so they win for the tokens they set.

The Forge's theme compiles the utilities that its Calendar page and its next-meetup widget use and no Halogen component does, such as the month grid's fixed layout and its days' height. Its components are plain ES modules in `public/build/halogen`, which its theme names as its source, and `npm run build:theme` rebuilds the theme from them.

### UI primitives

`@halogenhq/react` exports the components that the React renderer draws the panel with. They are shadcn/ui's components on its UI SDK base (`@ui-sdk/react`), in the Precision tokens, under their shadcn names and with their parts: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox` (with its chips and `useComboboxAnchor`), `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip` and `Icon`.

Their props are UI SDK's, which its documentation describes, both in `node_modules/@ui-sdk/react/docs` and at [ui-sdk.dev](https://ui-sdk.dev). Each component composes with `render`, as in `<Button render={<a href="/calendar" />}>`, and none needs a provider. Popovers, menus, selects, tooltips and dialogs render in place and open in the browser's top layer, with no portal, so an ancestor's `overflow-hidden` never clips them and no `z-index` is needed to lift them.

The page's import map gives a React asset module the panel's own copy of the package, so the application's React components match the panel in both modes and in its accent, without a copy of shadcn/ui of their own. Their classes are the renderer's, so they render styled with a custom theme or without one. [React components](plugins.md#react-components) explains how a module uses UI SDK through these components. The Forge's Calendar sits on a `Card` and marks the kind of each event with a `Badge`.

### CSS hooks

The panel marks its main parts with attributes whose names and places stay the same from one release to the next, and on every renderer, so a theme can restyle those parts without depending on a renderer's markup:

| Attribute | Marks |
|---|---|
| `data-halogen-layout` | The root of the layout, around the sidebar and the page. |
| `data-halogen-navigation` | The sidebar's navigation. |
| `data-halogen-page-header` | A page's heading, with its header actions. |
| `data-halogen-table` | A table with its tabs, search, filters and pagination: a resource's list, a relation manager's, or a table widget's. |
| `data-halogen-form` | A form's grid of fields. |

```css
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

## Icons

The panel's icons are lucide's, named by `halogen::Icon`, such as `Icon::Newspaper`, from the lucide release that the schema's list of icons follows and the renderer's lucide package draws. The panel also shows icons of its own accord, each named after the place it appears in, and `icons([(IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil"))])` replaces them with other lucide icons or with icons that the application's asset module registers. The Forge leads its sidebar with the anvil of its logo.

| `IconAlias` | Place |
|---|---|
| `DashboardNavigationItem` | The dashboard's item in the sidebar. |
| `SidebarGroupCollapseButton` | The chevron of a collapsible sidebar group. |
| `TopbarOpenDatabaseNotificationsButton` | The bell of the [database notifications](#database-notifications). |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | The theme choices in the user menu. |
| `UserMenuLogoutButton` | The logout in the user menu. |
| `TablesSearchField`, `TablesFiltersTriggerButton` | A table's search field, and the button that opens its filters. |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | The built-in [actions](actions.md), on a record and on the selected records. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The actions of a [relation manager](resources.md#relation-managers). |
| `ExportAction`, `ImportAction` | A resource's [export and import](resources.md#exports-and-imports) actions. |

`Icon::custom("forge-anvil")` names an icon that an asset module registers with `registerHalogenIcon`, from `@halogenhq/core/registry`, as an icon node: the elements of the icon's SVG, each its tag and its attributes, on lucide's 24 by 24 grid, in the format of lucide's `icon-nodes.json`. An icon node is data, not a component, so every renderer draws it as it draws lucide's own icons, at their size and in the color of the text around them. A custom icon goes wherever a lucide icon goes: a place in the table above, a navigation item or group, an action, a column or an entry. Its name is kebab-case, which the compiler checks in a `const` and the panel checks at run time everywhere else. An icon that no module registers leaves an empty space of an icon's size, and registering one name twice throws.

The Forge's anvil is filled rather than stroked, in the color of the text around it, as the panel's own icons are:

```js
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('forge-anvil', [
    ['path', { d: 'M4.5 7.5h15v3H15V21H9V10.5H4.5z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M6 3h12l1.5 3h-15z', fill: 'currentColor', stroke: 'none', opacity: 0.55 }],
]);
```

## Navigation

### The sidebar

The sidebar lists the dashboard first, then every resource and page in the order the panel registers them, sorted into the groups that their `navigation_group` names. A group is a value of a type that the application owns, usually an enum that derives `halogen::HasLabel`. The Forge's groups are its desks, `Desk::Newsroom` through `Desk::Administration`. A misspelt group is therefore a compile error rather than a stray heading.

`navigation_groups([..])` declares the groups in the order they appear, each a `NavigationGroup` with an optional `icon`. `collapsible()` lets a group fold under its heading, `collapsed()` starts it folded, and the browser remembers which groups each user folds. A group with an icon shows it beside its heading, and its items then show none. A group that a resource names without `navigation_groups` declaring it follows the declared ones, without an icon. Within a group, the items with a `navigation_sort` come first, lowest first. `navigation = false` keeps a resource or page out of the sidebar, and its URLs keep working.

`navigation_item(NavigationItem::new("Analytics").url(..))` adds a link that is neither a resource nor a page, with an `icon`, a `group`, a `sort` and `open_url_in_new_tab()`. `visible(AdminPolicy::view_analytics)` shows it only to the users that the policy method allows. `url_using(|user| ..)` computes the URL for each user, or from a typed target, as The Forge's "New post" item points at `PostResource::url(ResourcePage::Create)`. An item without a URL fails the boot.

Badges count what waits behind an item: a resource's [navigation badge](resources.md#labels-urls-and-navigation), a schema or custom page's `navigation_badge`, and an item's `badge(|user| async ..)`. They load after the page, so a slow count never holds it up, and `Badge::tooltip` says what a badge counts.

The sidebar is a navigation landmark, and its link to the current page is marked as current. A "Skip to content" link, the first thing that Tab reaches on a page, moves the focus past it to the page's heading. The toggle in the bar above the page, or `Ctrl`/`⌘`+`B`, narrows the sidebar to a rail of icons, and a cookie keeps it that way on the user's next visits. On the rail, a group with an icon becomes one menu of its items, a badge shrinks to a dot, and `brand_logo_collapsed` takes the logo's place.

`sidebar(Sidebar::new()..)` changes how the sidebar behaves. `fully_collapsible()` hides it completely instead of narrowing it, `without_collapsing()` keeps it open with no toggle, `width(..)` and `collapsed_width(..)` take CSS lengths, and `breakpoint(..)` sets the window width below which it opens over the page (see [Layout](#layout)).

### The user menu

The user menu sits at the foot of the sidebar, with the user's name and avatar, the theme choice and the logout. `user_name` shows another name than the model's `name`, and `user_avatar` gives the URL of an image that replaces the user's initials. `user_menu_position(UserMenuPosition::Topbar)` moves the menu to the bar above the page, and `without_user_menu()` removes it.

`user_menu_items([..])` adds a group of items above the theme choice. Each call adds one group, set apart from the others by a divider. An item is either a link, with an `icon`, a `color`, `open_url_in_new_tab()` and its own `visible`, or a typed `UserMenuAction`, added with `MenuItem::action::<ClearMyDrafts>()`. The action runs for the user at `{panel}/user-menu/actions/{name}`, after its confirmation or modal if it has one (see [User menu actions](actions.md#user-menu-actions)). The Forge's writers use one to clear their drafts when they start their pitches over. A [profile](#authentication-pages) page leads the menu under its navigation label, and the [translations](#languages) word the theme choice and the logout.

Logging out forgets what the browser keeps for the panel under `halogen:` in its storage: the lists' last queries, the tables' column layouts, the folded sidebar groups and the [recent records](#command-palette), so the next person at the browser sees none of it. The switch for single-key shortcuts in the [shortcut sheet](#keyboard-shortcuts) stays, since it belongs to the person at the keyboard rather than to an account.

## Layout

A page's content keeps to the middle of a wide window, under a bar that spans all of it. `max_content_width` bounds how wide the content grows, with a `halogen::Width` from `Width::Small` (24rem) to `Width::SevenExtraLarge` (80rem, 1280 px), which is the default, or `Width::Full` for no bound. [Modals](actions.md#modals-and-input) take their widths from the same scale. A page can set its own width: a resource with `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument to `#[halogen::page]`, and a [custom page](plugins.md#custom-pages) with `const MAX_CONTENT_WIDTH`. The Forge gives the whole window to its posts and meetups, the lists with the most columns, and to its month calendar. `simple_page_max_content_width` does the same for the login, password reset and email verification pages, with `Width::Small` unless set.

Every page of the layout has the same header: its heading and the actions beside it, a resource's, a [schema page](#schema-pages)'s, or a [custom page](plugins.md#header-actions)'s, which the server authorizes for the user and the renderer draws, whatever renders the page's content.

From a desktop down to a phone, the layout adapts:

- Below the `lg` breakpoint (1024 px), the sidebar steps out of the page and opens over it from its toggle, with a close button, so the page has the full width of a tablet held upright. `sidebar(Sidebar::new().breakpoint(Breakpoint::Md))` moves that point, with a `halogen::table::Breakpoint`, whether or not the sidebar collapses.
- The bar above the page stays at the top as the page scrolls, and a table wider than the window scrolls sideways inside its own box.
- A heading too long for its line wraps, and the header actions move below it when they don't fit beside it. The [breadcrumbs](#errors-and-breadcrumbs) end in an ellipsis instead of wrapping.
- Below `sm` (640 px), the breadcrumbs give way to one link back to the first crumb that leads somewhere, such as "Back to Posts". A page header with three or more actions keeps the first as a button and gathers the others in a menu. Dialogs rise from the bottom of the screen as sheets, on a phone and in a narrow desktop window alike.

### First paint and visits

A page paints before the renderer's script has loaded. From the props it already has, the server writes a frame of the layout into the page's HTML: the sidebar, with the brand name and the navigation that the user may see, collapsed if the user left it so and at the sidebar's widths and breakpoint; the bar above the page; and pulsing placeholders where the content goes. The login pages get a card of placeholders instead. The frame reads only Precision's tokens, so it looks the same under every renderer. On a slow connection, the user sees the frame while the script downloads, and the page takes its place as soon as the script renders. Screen readers skip the frame, its placeholders stop pulsing when the system asks for reduced motion, and an error page has none, because its layout depends on whether the panel admits the user.

Once the script runs, each visit loads only the next page's props. A sidebar link prefetches its page while the pointer rests on it, and a table row prefetches its record's page on mousedown, so a pointer that sweeps across a list starts nothing. A list's Create button paints the empty create form at once, from the resource's form that the list already holds, while the server sends the rest, such as the header's actions; whatever the user types in the meantime stays in the form. After a visit to another page, the focus moves to the heading of the page it opened, and screen readers announce its title, as a full page load would. A visit that keeps its URL, such as a sort or a save that fails validation, leaves the focus where it is.

## Command palette

`⌘K` on Apple devices, or `Ctrl+K` elsewhere, opens the command palette from any page of the panel, even while the focus is in a field. Typing filters it, and Enter or a click runs the highlighted item. It offers, in this order:

- **Recent records**: the last five records whose edit or View page the user opened, newest first, each with its model's label. The browser keeps only their titles and keys, for the user who opened them, and forgets them at logout.
- **Actions**: "Create {model}" on a list whose policy lets the user create, and the page's shortcuts: the header actions that declare [key bindings](actions.md#key-bindings), and the form's save, each with its keys, and disabled while it can't run.
- **Pages**: the dashboard and the sidebar's items, under their group's label. The server has already left out what the user may not open, so the palette never offers a resource that the user can't list. An item that opens in a new tab does so from the palette too.
- **Help**: the keyboard shortcuts, which open the [shortcut sheet](#keyboard-shortcuts).

The filter matches loosely, the typed letters in order rather than whole words, against each item's label and also against a record's model and a page's group, so "post" finds the recent posts by their model. It filters only what the palette lists and doesn't search the records themselves. An action run from the palette opens its modal, if it has one, after the palette has closed, and the focus moves on into that modal.

## Keyboard shortcuts

`?` opens the sheet of keyboard shortcuts. It lists the shortcuts that can run at the moment it opens, in sections, each with its keys as the user's platform writes them, such as The Forge's Publish as `⌥⇧P` on a Mac and `Alt+Shift+P` elsewhere, and named in full to screen readers:

- **Panel**: the command palette and the sheet itself.
- **This page**: the page's own shortcuts. These are the actions in the page's header that declare [key bindings](actions.md#key-bindings), and on the create and edit pages, `⌘S` or `Ctrl+S`, which [saves the form](resources.md#saving-the-form). The actions on a table's rows run on the row that has the focus, so the sheet lists them, marked as such, when a row has the focus as it opens.
- **Rows of the table**: on a page with a table, the keys that move along its rows, open the focused row's record and select the row (see [Rows and selection](columns.md#rows-and-selection)).

A shortcut with `⌘`, `Ctrl` or `Alt` runs even while the focus is in a field. A single-key shortcut, a character key without those modifiers, such as The Forge's `a` that approves the focused comment, doesn't run while the user types in a field. The page's shortcuts wait while a dialog is open, and a key that the focused control handles itself, such as Escape or an arrow key in an open menu, stays with that control.

The sheet's switch turns single-key shortcuts off altogether, for users who dictate to the browser or press keys by accident (WCAG 2.1.4). `?` is a single-key shortcut too, so with them off, the palette's Help item opens the sheet. An action bound to both a single key and a combination keeps its combination. The browser keeps the choice across logins. The keys of a table's rows stay on, because they act only while a row has the focus.

The panel checks the key bindings as it boots. Two actions of one page that share a binding fail the boot, which names both, and so does an action that takes `⌘K`, `?`, or on a create or edit page `⌘S`, or a binding that the browser can't match on every keyboard (see [Key bindings](actions.md#key-bindings)). The palette and the sheet load the first time the user opens them, so a page that never shows them never downloads them.

## Errors and breadcrumbs

When a page fails for a user whom the panel admits, such as a record that doesn't exist (`404`) or an edit page that the policy refuses (`403`), the error renders inside the panel's layout. The sidebar stays, the breadcrumbs lead to the sidebar item that the URL belongs to, and the page shows a message for the status, or the policy's own message for a `403`, with links back and to the dashboard. Anyone else gets a standalone error page, which offers a guest the login.

Writes report their outcome in toasts. They stack at the foot of the window, at its right edge from `sm` up, in a region that screen readers know as Notifications. A toast has its status's icon, a title, a body, its actions and a close button, and a danger toast is announced at once, interrupting whatever the screen reader was saying. A save that fails stays on its form and shows a toast instead of an error page. So does a request that the server refuses before the panel sees it, which Inertia would otherwise show in a dialog of its own: a method that the route doesn't take (`405`), a body over the limit (`413`) or a timeout (`503`). The network's own failures have the toasts of [Drafts and network failures](#drafts-and-network-failures).

`error_notification(StatusCode::PAYLOAD_TOO_LARGE, "Too large to save", "..")` puts the application's own words in the toast of a status, as The Forge tells its writers how large a photo may be. An error that carries a message for the user, such as a policy's refusal, keeps that message. A server error's toast says only that the save failed, unless `APP_DEBUG` is on: then it adds the error's message and the file, line and column it came from, so a developer finds it without reading a log. `without_error_notifications()` turns these toasts off, and each failure renders as it would without them: a failed save as the error page, an expired page as the framework's `419`, and a refused request in Inertia's dialog.

The bar above each page holds its breadcrumbs, a trail that ends with the current page; on a phone, a link back to the first crumb stands in for them (see [Layout](#layout)). On an edit page, the record's crumb leads to its View page when the user may view it, and a single crumb that would only repeat the heading is left out. `without_breadcrumbs()` removes them from every page.

## Drafts and network failures

A resource's create and edit forms remember what the user typed and didn't save, in the page's entry in the browser's history. When the user returns to the form through the history, with Back or Forward or from another site, the form opens with those changes under the notice "Restored unsaved changes". Its Discard button starts the form over: from the record on the edit page, and from the defaults on the create page. A reload starts the form over too, since Inertia drops a page's remembered state on a reload.

A draft leaves out every password, every file upload, and every repeater or builder that holds one, so the history never holds a secret. A save forgets the draft unless it fails, and a more recent version of the record, saved by anyone, discards it. With the panel's [history encryption](security.md#history-encryption), the browser keeps the draft encrypted and a logout makes it unreadable; `without_history_encryption()` leaves it in the history as plain data.

When the network fails, the panel says so:

- While the browser is offline, every page says so in a banner under its top bar, a status region that screen readers announce.
- A visit that fails to load its page, such as one from the sidebar, shows a toast whose Retry button repeats it.
- A write that the network fails, other than a form's save, shows a toast saying that nothing was saved. It offers no retry, since repeating a write isn't always safe.
- A form's save that the network fails keeps everything the user typed and says "Not saved, you're offline", with a Retry button. Once the browser is back online, the form saves again by itself, once. The [version check](resources.md#stale-saves) stops that late save from overwriting one made in the meantime.

A background reload, such as a widget's poll, fails quietly under the banner. `unsaved_changes_alerts()` asks the user to confirm before they leave a form with unsaved changes (see [Requests and writes](#requests-and-writes)).

## Languages

Halogen's interface speaks English, from its `en` catalog, [`resources/lang/en.json`](../resources/lang/en.json). `translations(locale, json)` teaches it another locale, or, given `en`, rewords some of its English messages. The JSON maps the catalog's keys to messages, as in `{ "resources.created": "Đã tạo." }`. A key that the JSON leaves out falls back to English, and a key that the catalog doesn't have, such as a misspelt one, fails the boot. A plural message takes one key per CLDR category (`key.one`, `key.other`, …), and the `layout.direction` message, `ltr` or `rtl`, sets `<html dir>`. The Forge loads its Vietnamese with `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))`.

`locale("vi")` sets the panel's locale, `en` unless set, which needs messages from Halogen or from `translations`. `locale_using(|request, user| ..)` picks a locale for each request, from the user's settings, the `Accept-Language` header or anything else that the request carries. When it returns `None`, or a locale without messages, the request gets the panel's locale. A regional tag without messages of its own reads its language's, so `vi-VN` reads `vi`. The Forge serves each staff member in the language they chose, and a guest in the browser's first language.

Halogen's catalog holds Halogen's words. The labels in the application's builders are the application's own, and a label given as text, such as `label("Starts")`, reads the same in every locale. An application in several languages keeps its words in a catalog of its own: an enum that derives `Catalog`, with one variant per key and each locale's messages as a flat JSON object, the format of Halogen's catalogs. A variant's key is its name in snake case unless `#[key("..")]` names another. The builders take a variant wherever they take a label, so the compiler checks every key, and the panel renders the message in the request's locale, falling back to `en`:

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

The messages usually live in files, as in `en = include_str!("../lang/newsroom/en.json")`. `.catalog::<Newsroom>()` registers the catalog, and the boot checks it against the panel's locales, `en` and those that `translations` adds. It fails when a locale has no messages in the catalog, when a locale lacks the message of a key, and when the messages hold a key that the enum doesn't declare, such as a misspelt one.

Fields, columns, filters, table tabs, entries, export columns and actions all take a catalog key as their label. The application's own code reaches the same messages, in the request's locale, through a key's `Display` or its `message()`, as it reaches the labels of a `HasLabel` enum, and `message_with(&[("count", &3)])` also fills in `:name` placeholders. The labels that macros and pages take as constants, such as a resource's `model_label` or a custom page's `TITLE`, stay as written.

## Time zones

Every date and time that the panel shows or reads is in the panel's time zone, whatever the browser's: the date and time columns and entries, the pickers of instants, the days that date filters compare, and the timestamps that exports write. `timezone("Asia/Ho_Chi_Minh")` sets the zone by its IANA name. It is UTC unless set, the zone of laravel-rust's clock, and a name outside the zone database fails the boot. `timezone_using(|user| ..)` gives each logged-in user a zone of their own, such as one from their settings. A user without one, or with a name outside the database, gets the panel's zone, as guests do. The Forge runs on Hanoi time, and staff who work elsewhere read times in the zone an admin sets for them on the Staff form.

A picker of an instant takes what the user types as a time in that zone, shows the zone beside its input, and sends the instant in UTC, and its `min_date` and `max_date` are days in that zone. `DateTimePicker::timezone` pins one picker to a zone of its own, as The Forge sets its meetups in Hanoi time wherever the organiser is (see [Dates and times](fields.md#dates-and-times)). A date alone, from a `civil::Date` column, and a wall time, from a `civil::DateTime` column, belong to no zone and read the same everywhere. Exports write instants in ISO 8601 with the zone's offset, as `2026-03-05T03:00:00+07:00`, and a queued export writes in the zone of the request that queued it.

The application's code asks for the request's zone with `halogen::i18n::timezone()`, which is how The Forge's Calendar puts each post and meetup on the right day for its user. Its React components get the zone from `@halogenhq/react`'s `useTimeZone()` and pass it to `@halogenhq/core`'s `formatDate`, so a moment reads as it does in the panel's own columns (see [React components](plugins.md#react-components)).

## Requests and writes

These options shape the panel's requests and writes:

- `database_transactions()` wraps every write in a database transaction, around the policy check, the validation, the resource's hooks, the relationship syncs and the `at_dispatch` listeners of its write events, so that a failure in any of them rolls the whole write back (see [Resources](resources.md#transactions-and-write-events)).
- `resource_create_page_redirect(RedirectPage::Index)` and `resource_edit_page_redirect(..)` choose where every resource's create and edit pages go after a save, which is the record's edit page unless set (see [After a save](resources.md#after-a-save)).
- `unsaved_changes_alerts()` asks the user to confirm before leaving a create or edit form, or an action's modal, with changes they haven't saved, whether they follow a link, close the tab or reload it.
- `middleware(..)` adds the application's middleware to every route of the panel, the login page included. It runs after Halogen's own stack, so it can read the request's CSP nonce. `auth_middleware(..)` adds it to the routes of logged-in users only. The Forge uses the pair to have browsers revalidate every page of the panel and never store a page of a logged-in user.
- `content_security_policy(|csp| ..)` adjusts the panel's strict Content Security Policy, as `csp.add(Directive::ImgSrc, ["https://cdn.example.com"])` does for a CDN of avatars, or as `csp.report_to_panel()` does to log what the policy refuses, which The Forge uses (see [Security](security.md#content-security-policy)).
- `without_history_encryption()` keeps the pages in the browser's history, and the forms' [drafts](#drafts-and-network-failures) in them, unencrypted, which a panel served over plain HTTP needs (see [Security](security.md#history-encryption)).
- `max_pending_upload_bytes(64 * 1024 * 1024)` limits how many bytes of uploads one user can have waiting for a save (see [Security](security.md#file-uploads-and-rich-editor-attachments)).
- `files_disk("local")` names the private disk for the panel's own files, the uploads waiting for a save and the files of exports and imports, in place of the default disk. `allow_public_files_disk()` accepts a public one (see [Security](security.md#exports-and-imports)).
- `path("/backoffice")` mounts the panel at a path other than `/admin`.

## The dashboard

The panel's home page is its dashboard: a grid of [widgets](#widgets), with an optional form of filters above them that the widgets read. A panel without a dashboard shows links to its pages there instead. A dashboard is a type that implements `Dashboard`, registered with `.dashboard::<AdminDashboard>()`. Its filters are a struct that derives `halogen::Input`, as an action's input does. The Forge's narrow its charts to a range of days:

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

`Dashboard::filters` lays out the form of the filters, and `Dashboard::widgets` lists the widgets in the order they appear:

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
            // Comments arrive while the moderators work through the queue.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)))
    }
}
# fn main() {}
```

A widget that declares `type Filters = DashboardFilters` reads the days that the form names, and a widget with `()` ignores them. `const TITLE` gives the dashboard another heading than "Dashboard", and `fn columns()` lays out the grid in another number of columns than two from the `md` breakpoint up.

### Dashboard filters

The form of the filters is built as a schema page's form is, over the `Filters` struct. Its values travel in the query string, as `filters[from]`, so a filtered dashboard is a link to share. Before any widget runs, each request validates the values by the fields' rules, which also fill in the defaults. Invalid filters show their errors on the form, and the widgets read the defaults instead. A dashboard without filters declares `type Filters = ()`.

## Widgets

A widget is a type that implements `Widget`. `HEADING` and `DESCRIPTION` title it, `Content` is the kind of thing it shows, and `content` computes that from a `Context`, which holds the user, the dashboard's filters, and on a resource's page, the list's table query or the record's key. A widget counts only what its user may see: `context.scope::<Post>(Post::query())` narrows a query to the records that the user may list on the posts resource. `laravel make:halogen-widget PostsOverview` writes a stats overview, `--chart` a chart, and `--table --resource PostResource` a table.

| Content | Shows |
|---|---|
| `StatsOverviewWidget::new([..])` | Figures side by side, each a `Stat` with a `description`, a `description_icon`, a `color`, a `chart` of its trend and `money("VND")`. `Stat::count::<Post>()`, `sum`, `avg`, `min` and `max` compute one over the model's query or `.query(..)`. |
| `ChartWidget::line()`, `bar()`, `area()`, `pie()`, `doughnut()` | A chart of `labels` and `dataset`s, or of a `trend`, as `Trend::count(query, Post::created_at).per(Interval::Day).last(30)` computes one. |
| `TableWidget::<CommentResource>::new()` | A resource's table under its own query string, with `filter`, `default_sort` and `per_page`, authorized by the resource's `view_any`. |
| A struct that implements `CustomWidget` | A component of the application's asset module, rendered with the struct as its `data` (see [Plugins](plugins.md#custom-fields-columns-and-entries)). |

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

The panel authorizes each widget for the user before any of its queries runs. A widget's data is a page prop of its own, which the page requests right after it renders, so a slow widget holds up none of the others and a failing one shows its error in its own place. `add` lists a widget as it is, and `add_with` sets its options:

| Option | Does |
|---|---|
| `can_view(PostPolicy::view_fee)` | Shows the widget only to the users that the policy method allows. Anyone else neither sees it nor receives its data, and its content never runs for them. |
| `eager()` | Delivers its data with the page itself rather than just after it. |
| `poll(Duration::from_secs(30))` | Fetches its data again at that interval for as long as the page stays open. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, then, until the second, shown while it is computed again in the background. The cache key holds the widget, the filters, the table query or record, and the user. |
| `column_span(2)`, `column_span_full()` | How many of the grid's columns it covers. |

A resource's pages hold widgets too: `header_widgets` lists the ones above its list and record pages, and `footer_widgets` the ones below. The Forge's posts list opens with a chart of the posts published each week.

## Schema pages

Some pages edit no resource's records. A schema page belongs to no resource and is laid out in Rust with the fields and layouts of a resource's form, as The Forge's Settings page edits the magazine's settings. `#[halogen::page]` turns an `impl` block with a `components` function into a page, and `.page::<SettingsPage>()` registers it:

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

The page lives at `{panel}/{slug}`, here `{panel}/settings`. It shows in the sidebar to the users that its policy method allows, and anyone else who opens it gets a `403`. The `impl` block may define:

- `components`, the only required function, which lays out the form over the page's data: a struct that derives `halogen::Input`, or `()` for a page without data.
- `mount(user)`, sync or `async`, which loads the data that the form opens with. A page without it opens on the fields' defaults.
- `submit(user, data)`, sync or `async`, which receives the data once it passes the fields' rules; a field that the user may not change keeps its value from `mount`. It returns an [`ActionResult`](actions.md#results-and-notifications): `ActionResult::none()` stays on the page with the toast "Saved.", a result with a toast of its own shows that one instead, and a result with a `redirect` goes there. A client error, such as `laravel::abort_with(409, "..")`, shows its message in a danger toast and keeps what the user typed. A page without `submit` shows its form read-only.
- `header_actions`, which lists the [page actions](actions.md#page-actions) shown beside its heading.
- `navigation_badge(user)`, sync or `async`, which puts a badge on its sidebar item.

Once the page has a `submit`, its form can hold [form actions](actions.md#form-actions), such as The Forge's "Send a test email" beside the contact address. The macro requires `policy`, and takes `user`, `slug`, `title`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation = false` and `max_content_width` (see [Layout](#layout)). Unless set, the slug and the title come from the type's name without `Page`. `laravel make:halogen-page Settings` writes a schema page.

A schema page needs no frontend code of the application's, so it renders the same on every renderer. When a form can't express a page, as with The Forge's month calendar of posts and meetups, the application writes a [custom page](plugins.md#custom-pages) instead, whose content a component of the renderer or a custom element renders. A custom page lists its header actions as a schema page does, with the same `PageAction` types, and the layout draws them in the same header (see [Header actions](plugins.md#header-actions)).

## Database notifications

Database notifications are messages that wait for a user until they read them, such as the news that an editor published their post. `database_notifications::<DatabaseNotification>()` stores them in a table of the application and puts a bell with the unread count in the bar above the page. The bell opens a drawer, where users mark each notification read or unread or remove it, and mark all of them read or clear them. `laravel halogen:install --notifications` writes the model, marked `#[halogen::database_notification]`, and the migration of its table. `send_to_database` then delivers any [notification](actions.md#results-and-notifications) to a user's drawer:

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

A notification sent inside a write's transaction is stored only if the write commits. The bell refreshes its count every 30 seconds; `database_notifications_polling_interval` sets another interval, and `without_database_notifications_polling()` refreshes it only as pages load. Queued exports and imports tell their user that they are done in the same way, with a link to the file. [Testing](testing.md#database-notifications) shows how a test asserts on the notifications it sends.

## Reference

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Admits the users that the policy method allows. |
| `renderer::<React>()` | Chooses the [renderer](#the-renderer) that draws the panel, which every panel needs. |
| `path("/backoffice")` | Mounts the panel somewhere other than `/admin`. |
| `without_login`, `login_rate_limit`, `password_reset`, `email_verification`, `profile` | [Authentication pages](#authentication-pages). |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest` | [Branding](#branding-and-theme). |
| `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode` | The [theme](#branding-and-theme): brand colors, fonts, and light and dark mode. |
| `theme` | Loads the application's [custom theme](#custom-theme) in place of the renderer's stylesheet. |
| `icons` | Replaces the panel's own [icons](#icons). |
| `navigation_groups`, `navigation_item`, `sidebar`, `user_menu_items`, `user_menu_position`, `without_user_menu`, `user_name`, `user_avatar` | [Navigation](#navigation). |
| `max_content_width`, `simple_page_max_content_width` | The [layout](#layout). |
| `error_notification`, `without_error_notifications`, `without_breadcrumbs` | [Errors and breadcrumbs](#errors-and-breadcrumbs). |
| `translations`, `locale`, `locale_using`, `catalog` | [Languages](#languages). |
| `timezone`, `timezone_using` | [Time zones](#time-zones). |
| `database_transactions`, `resource_create_page_redirect`, `resource_edit_page_redirect`, `unsaved_changes_alerts`, `middleware`, `auth_middleware`, `content_security_policy`, `without_history_encryption`, `max_pending_upload_bytes`, `files_disk`, `allow_public_files_disk` | [Requests and writes](#requests-and-writes). |
| `dashboard` | The [dashboard](#the-dashboard). |
| `resource::<PostResource>()` | Adds a [resource](resources.md), in the order the sidebar lists them. |
| `page`, `custom_page` | Adds a [schema page](#schema-pages) or a [custom page](plugins.md#custom-pages). |
| `database_notifications`, `database_notifications_polling_interval`, `without_database_notifications_polling` | [Database notifications](#database-notifications). |
| `asset_module`, `render_hook`, `plugin::<Redirects>()` | Loads an [asset module](plugins.md#asset-modules), renders a component in a [render hook](plugins.md#render-hooks), and registers a [plugin](plugins.md#writing-a-plugin). |
| `readiness_route` | Answers a deploy's [readiness probe](deployment.md#checking-a-release) at `{panel}/ready` with the checks of `halogen:doctor`. |

Every panel has the command palette, the keyboard shortcuts, the drafts and the handling of network failures, which take no option.

As the application boots, the panel checks its renderer, resources, pages, theme, catalogs, key bindings and plugins, and fails the boot with a list of every problem rather than serve a panel that would misbehave (see [the boot check](testing.md#the-boot-check)).
