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
- [Form defaults](#form-defaults)
- [Languages](#languages)
- [Time zones](#time-zones)
- [Requests and writes](#requests-and-writes)
- [Dashboards](#dashboards)
- [Widgets](#widgets)
- [Schema pages](#schema-pages)
- [Database notifications](#database-notifications)
- [Saved views](#saved-views)
- [Reference](#reference)

## Introduction

A panel is a Laravel for Rust service provider. Everything it serves lives under one path: its pages, its login pages and its renderer's bundle. The path is `/admin` unless `path("/backoffice")` mounts the panel elsewhere. Its routes don't go through the application's `web` routes but through a middleware stack of the panel's own, with encrypted cookies, the session, CSRF protection, the request's locale, Inertia and a strict Content Security Policy.

[Installation](installation.md) runs `halogen:install`, which writes the panel into `src/admin/mod.rs`, writes a [dashboard](#dashboards) without widgets into `src/admin/dashboard.rs` to be its home page, and registers the panel in `src/app.rs` with `providers.add(admin::panel())`.

A panel is typed by the application's user model, as in `Panel<User>`, and its users log in through the session guard with the model's login field and their password. `Panel::new` takes the rule that decides who may use the panel at all: a policy method that reads the user and no record, such as `AdminPolicy::view_panel`. The rule is asked again on every request of a logged-in user, so a user whose access is taken away is shut out at their next click. `halogen::any_user` admits every logged-in user; it is meant for development, and [`halogen:doctor`](deployment.md#checking-a-release) flags it in every other environment.

## The Forge's panel

Halogen's reference application, The Forge, is a software magazine whose staff run the newsroom, the events and the audience from one panel. Here is that panel, cut down to three of its ten resources and without the Vietnamese messages that [Languages](#languages) adds:

```rust
# use app::*;
use halogen::form::FormDefaults;
use halogen::{
    AssetModule, Colors, HasLabel, Icon, IconAlias, MenuItem, NavigationGroup, NavigationItem, Panel, ResourcePage,
    ThemeColor,
};
use halogen_react::React;
use laravel::http::StatusCode;
use laravel::http::middleware::CacheHeaders;
use laravel::time::ToSpan;

use crate::admin::actions::ClearMyDrafts;
use crate::admin::auth::StaffLogin;
use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::admin::{dashboard, pages, plugins, profile, resources};
use crate::models::{DatabaseNotification, PostPolicy, SavedView, User};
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
        .login::<StaffLogin>()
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
        .form_defaults(FormDefaults::new().without_seconds())
        .error_notification(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Too large to save",
            "Images must be under 16 MB: export a smaller one and try again.",
        )
        .database_notifications::<DatabaseNotification>()
        .saved_views::<SavedView>()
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
        .dashboard::<dashboard::AudienceDashboard>()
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
        .exports_retention(2.days())
        .readiness_route()
}
# fn main() {}
```

The whole panel is one chain of builder calls. Whatever the panel constructs itself is named by its type: the renderer, the login page, the dashboards, the resources, the pages and the plugins, as in `.renderer::<React>()`, `.login::<StaffLogin>()` and `.resource::<PostResource>()`. Whatever may differ between deployments takes either a `&'static str` or an owned `String`, so the configuration or the environment can supply it: the path and the home URL, the brand name and the logos' URLs, the fonts, the theme and the asset modules, the locale and the time zone, the labels and URLs of navigation and user menu items, and the sidebar's widths.

The sections that follow go through the panel as a user meets it: the renderer that draws it, the login, how it looks, how to find one's way around it and work it from the keyboard, what happens when something fails, how its forms behave, its languages and its clock, and finally what its pages hold: dashboards, widgets, schema pages, notifications and the views that users keep of its lists. Every option is listed in [the reference](#reference).

## The renderer

In Rust, Halogen describes a panel as a schema; in the browser, a [renderer](renderers.md) draws that schema. `renderer::<React>()` picks `halogen-react`, Halogen's renderer, which draws with React and whose built bundle is embedded in the application's binary. The bundle holds the script, the stylesheet, the fonts and one chunk per page, and the panel serves it under `/vendor/halogen-react/`, each file at its content hash, so a panel runs without a frontend build and without Node.

Everything this page says about the browser is what `halogen-react` draws. The renderer is also what the application's own frontend code targets: the [custom theme](#custom-theme) imports the renderer's stylesheet, an [asset module](plugins.md#asset-modules) names its renderer, as `AssetModule::new::<React>(..)` does, and the generators write components for it. Components written as [custom elements](plugins.md#custom-elements), which the generators write with `--element`, work under every renderer.

A panel without a renderer doesn't boot, and neither does one whose renderer was built for a schema version other than its `halogen`'s; the boot report says which (see [the boot check](testing.md#the-boot-check)).

## Authentication pages

A guest lands on the login page, `{panel}/login`, whose form asks for the login, the password and "Remember me". The focus starts on the login, both inputs carry the `autocomplete` tokens that password managers fill, and a button beside the password shows what was typed. The login is checked as its field writes it, which trims it like any other typed text (see [Form defaults](#form-defaults)), so an address pasted with a space before or after it still logs its user in. A user whom the panel's access rule refuses gets the same answer as a wrong password, so the page never reveals who has an account.

Each failed attempt counts against two limits: one login from one IP address may fail five times a minute, and the address has a limit of its own across every login it tries (see [Security](security.md#panel-access)). `login_rate_limit(Limit::per_minute(10))` sets the address's limit, five a minute by default. Past either limit, the form keeps what the user typed, and an error under the login, which takes the focus, says how many seconds to wait, as in "Too many attempts. Try again in 42 seconds.". A login that succeeds resets its own count.

Each of the other account pages is one call:

- `without_login()` removes the panel's login page and sends guests to the application's own, the handler marked `#[laravel::auth::page(login)]`.
- `password_reset()` adds a "Forgot password?" link under the login form. At `{panel}/forgot-password` the user asks for a link, and the reply is the same for every address, with or without an account. laravel-rust's `ResetPasswordEmail` sends the link to `{panel}/reset-password/{token}` through the queue, so a worker has to run. An email that can't be queued is reported through Laravel for Rust's error reporting, and the user sees the same reply all the same. A link works once and for 60 minutes, and setting the password logs the user out of their other sessions. Both pages take two requests a minute from one IP address, and the page that sets the password also two for one login; past that, each keeps its form and names the wait, as the login does. "Back to login" under the request form is a plain link.
- `email_verification()` keeps a user whose email address is unverified at `{panel}/verify-email` until they verify it, with a button that sends another link. The user model derives `MustVerifyEmail`. The link opens the application's page marked `#[laravel::auth::page(verify_email)]`, which returns the user to the panel.
- `profile::<ProfilePage>()` gives every user a [schema page](#schema-pages) of their own record, at the top of the user menu. Under its form, a user changes their password by typing the current one, which logs them out of their other sessions. With `email_verification()`, saving an unverified address sends it a link straight away. `laravel make:halogen-page Profile --profile` writes the page.

### Login pages of your own

`login::<StaffLogin>()` makes a type of the application the login page, to add words above the form, arrange its fields differently, or check something before the password. The type implements `halogen::auth::Login`, whose `form` builds the page's form from the panel's own fields: the login, the password and "Remember me". The Forge's login page tells whoever arrives that the panel is for the magazine's staff, and reminds newcomers where their password comes from:

```rust
# use app::*;
use halogen::Status;
use halogen::auth::{Login, LoginFields};
use halogen::form::{Callout, Form};

use crate::models::User;

/// The panel's login page: the login form under a notice that the panel is for the magazine's staff.
pub struct StaffLogin;

impl Login for StaffLogin {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
        form.components((Callout::new("For The Forge's staff")
            .description("New colleagues set their password from the link in their invitation.")
            .status(Status::Info),))
            .components(fields)
    }
}
# fn main() {}
```

The form is a one-column Halogen form, with the fields and layouts that a resource's form has. `LoginFields` carries the three panel fields as `login`, `password` and `remember`. Each is a field builder that takes any further modifier, such as `helper_text`, so a page may also place them one by one; a form that leaves them out logs nobody in. The login that the form validates is the one checked against the password and counted by the throttle, so a modifier that changes what its field writes, such as a `dehydrate_state` that lowercases the address, changes which login logs in.

`type Data` is what the form collects beyond the panel's fields: `()`, or a struct that derives `halogen::Input`, whose keys the page's own fields take, such as a captcha's token. The form validates them with their fields' rules, and then `authenticate(data, request)` checks the request, before the password is checked. An error refuses the login and counts as a failed attempt, and an `InvalidInput` on a field shows beside that field. Since the password hasn't been checked at that point, the refusal says nothing about the account.

`password_reset_pages::<RequestReset, NewPassword>()` gives the password reset pages of the application's own in the same way. The first type implements `RequestPasswordReset`, whose `form` lays out `RequestPasswordResetFields`, the login. The second implements `ResetPassword`, whose `form` lays out `ResetPasswordFields`: the link's login, read-only, the new password and its confirmation. Each has a `Data` and an `authenticate` of its own. The page that asks for a link looks the login up as its field writes it, and replies alike to every request that its `authenticate` allows. The page that sets the password takes the login exactly as the link carries it, since the token was issued for that login. `password_reset()` is this call with the panel's own two pages.

### Paths and passwords

`login_route_slug("sign-in")` moves the login page to `{panel}/sign-in`, and `request_password_reset_route_slug` and `reset_password_route_slug` move the two password reset pages; the emailed link then opens `{panel}/{slug}/{token}`. A slug is one path segment made of letters, digits, `-` and `_`. Any other slug fails the boot, and so does a resource or page whose slug is one of these, since the login pages would shadow its routes.

`without_revealable_passwords()` removes the reveal button from the panel's own password inputs: the login's, the new password of a reset, and the profile's password change. In the application's forms, a `TextInput` shows that button only with its own `revealable()`.

## Branding and theme

The panel's name tops the sidebar and ends the title of every browser tab, as in "Posts · The Forge". Unless `brand_name` gives another, it is the application's name, `APP_NAME`, which the panel reads from the configuration when it registers; The Forge sets it in its `.env`. A panel without a logo shows its name beside a monogram of its initials, in the sidebar and on the login page. The name or the logo in the sidebar links to the panel's [home page](#the-home-page).

- `brand_logo("/logo.svg")` puts a logo in the name's place, in the sidebar and on the login page, and the name becomes the logo's text alternative. `dark_mode_brand_logo` gives dark mode its own logo, and `brand_logo_height` sets the height of both, `1.5rem` by default.
- `brand_logo_collapsed("/logo-mark.svg")` is the smaller mark that replaces the monogram while the [sidebar](#navigation) is narrowed to its icons.
- `favicon` sets the icon of the panel's tabs, and `touch_icon("/apple-touch-icon.png")` the 180 px square that a phone places on its home screen.
- `theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))` tints the browser's chrome around the page, such as a phone's status bar, in the color of whichever mode is on screen.
- `manifest()` serves a web app manifest at `{panel}/manifest.webmanifest`, built from the brand name, the panel's path, the touch icon and the theme color, so the panel can be installed as an app of its own.

### Precision

The panel is drawn in Halogen's design system, Precision: graphite surfaces with one cobalt accent, Inter for text and JetBrains Mono for code, compact controls that grow to 44 px on touch screens, and motion that stops when the system asks for reduced motion. Each color, surface, line, font, radius, shadow, duration and density is a Precision token, a CSS variable with a value for light mode and another for dark. The tokens belong to `@halogenhq/core`, so every renderer's stylesheet reads the same ones. In both modes, text reaches a contrast of at least 4.5:1 against its background, and each control's boundary and focus ring, like each mark of a chart, at least 3:1. A [custom theme](#custom-theme) can override any of these variables.

### Brand colors

`colors(Colors::new().primary("#1447e6"))` replaces Precision's accent with a brand color. Any opaque CSS color will do: a hex value such as `#1447e6`, a name such as `royalblue`, or a function such as `rgb(20 71 230)`, `hsl(225 84% 49%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0 1 0)`. A color outside sRGB keeps its lightness and hue and loses chroma until it fits.

From that one color the panel derives every shade it uses, in light mode and in dark: the solid fill of buttons, switches and selections, the white or near-black text on that fill, its hover, the subtle background of badges and callouts, and its text on a page. Every shade keeps the brand's hue and chroma, starts at the lightness of Precision's matching shade, and moves lighter or darker until its text reaches 4.5:1 on Precision's surfaces. The primary color also sets the focus ring and the first color of charts, at 3:1. The Forge's accent is the blue of the anvil in its logo.

`success`, `warning`, `info` and `danger` replace the matching colors of `halogen::Color` the same way, and `gray` replaces the neutral color of gray badges, switches and buttons. Surfaces and text stay in Precision's graphite. A translucent color, or text that isn't a CSS color, panics while the panel is built, so a typo stops the boot.

### Fonts

The panel serves Inter and JetBrains Mono itself, as files of its renderer's bundle under `/vendor/halogen-react/assets/`, through the bundle's `fonts.css`, which each page links ahead of its main stylesheet. `font(Font::new("Lexend").url("/fonts/lexend.css"))` sets the panel's text in another family, `mono_font` does the same for code and slugs, and `serif_font` sets the theme's serif, which is the system's by default.

Because the panel's Content Security Policy loads fonts and stylesheets only from the panel's own origin, the application serves a font's `@font-face` stylesheet and its files itself, as a Fontsource package ships them. A font installed on the system, or one whose `@font-face` rules sit in the custom theme, needs no URL. A family that is empty, or that contains a quote, a backslash, `;`, `{`, `}`, `<` or `>`, panics while the panel is built.

### Light and dark

The user menu offers three themes: light, dark and system. The choice is kept in an `appearance` cookie, and the server renders each page in that theme from the first paint, with no script in `<head>`. The system theme follows the browser's client hint. For a browser that sends no hint, such as Safari or Firefox, the panel uses the color scheme that the renderer detected on an earlier page, so only a first visit may paint light before turning dark.

`default_theme_mode(ThemeMode::Dark)` sets the theme of users who haven't picked one, the system's by default. `without_theme_switcher()` removes the choice from the user menu, so every page shows the default theme. `without_dark_mode()` shows every page light and `force_dark_mode()` every page dark, and both remove the choice too.

## Custom theme

The renderer's stylesheet holds the Tailwind utilities that the renderer's own components use, and nothing more. The application's components, which are the custom fields, columns, entries, widgets, render hooks and pages of its [asset modules](plugins.md#asset-modules), are styled with Tailwind utilities as well, so they need a stylesheet that also holds theirs. The custom theme is that stylesheet: one Tailwind compile of the renderer's stylesheet together with the application's components, which the panel loads in place of the renderer's own.

`laravel make:halogen-theme` sets it up from the renderer's template: it writes the entry, `resources/css/halogen/theme.css`, and adds `.theme("/build/halogen/theme.css")` to the panel. The entry imports the renderer's stylesheet, `@halogenhq/react/app.css` for `halogen-react`, and names the application's components as sources:

```css
@import '@halogenhq/react/app.css';

/* Your components and custom elements, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
@source '../../../public/halogen';
```

`@halogenhq/react/app.css` is the whole stylesheet of the React renderer: Tailwind, the preset, `@halogenhq/core`'s Precision tokens, which the preset maps to utilities, and the renderer's components as a source, which Tailwind finds wherever npm installed the package. Its first line declares the `ui-sdk` cascade layer, where UI SDK, the library under the renderer's components, keeps the small amount of CSS those components need, such as the rule that keeps a closed popup hidden. A layer declared first ranks below all later ones, so every class of Halogen's and of the application's wins over UI SDK's CSS. That only holds while the import is the entry's first rule, so keep it first.

The renderer's stylesheet switches off Tailwind's automatic source detection, so the theme compiles the utilities of exactly the directories its `@source` lines name. Those are the two directories the generators write the application's components into: `resources/js/halogen` for the renderer's components, which a build bundles into an asset module, and `public/halogen` for [custom elements](plugins.md#custom-elements), which the panel loads as they are. Tailwind skips a directory that doesn't exist, so the theme builds before either holds a component. A component kept anywhere else needs its own `@source` line.

Install the renderer's package and Tailwind's CLI, as `make:halogen-theme` prints, and build the theme into the public directory on each deploy, or with `--watch` during development:

```sh
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The application's classes read the panel's variables: `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` follow the mode, the `colors` and the fonts, and the `dark:` variant follows the panel's theme. With every utility in one compile, Tailwind orders them as in any single stylesheet, so a plain class of an application component never outranks one of the renderer's variants, such as the thicker border of a checked radio button. A second compile loaded next to the first would put its utilities later in the cascade, which is why the theme replaces the renderer's stylesheet instead of joining it.

Since the theme holds the classes of the renderer's components, rebuild it after every Halogen update, not only when your own components change. The page loads it at its content hash, as `?id=`, and that hash is part of the panel's Inertia version, so a deploy that changes the theme reloads the pages that browsers have open. The panel fails to boot when the theme's URL isn't a path in the public directory, or when the file is missing as the server starts. The renderer's fonts keep their own stylesheet next to the theme.

Below its import, the theme may override any token under `:root` and `.dark`, such as `--radius` or `--card`. The panel applies its `colors` and fonts after the theme, so those take precedence for the tokens they set.

The Forge's theme compiles the utilities that its Calendar page and its next-meetup widget use and no Halogen component does, such as the month grid's fixed layout and the height of its days. Its components are plain ES modules in `public/build/halogen`, which the theme names as its source, and `npm run build:theme` rebuilds the theme from them.

### UI primitives

`@halogenhq/react` exports the components that the React renderer builds the panel with: shadcn/ui's components on its UI SDK base (`@ui-sdk/react`), styled with Precision's tokens, under their shadcn names and with their parts. They are `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox` (with its chips and `useComboboxAnchor`), `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip` and `Icon`.

Their props are UI SDK's, documented in `node_modules/@ui-sdk/react/docs` and at [ui-sdk.dev](https://ui-sdk.dev). Each one composes through `render`, as in `<Button render={<a href="/calendar" />}>`, and none needs a provider. Popovers, menus, selects, tooltips and dialogs render where they are declared and open in the browser's top layer, without a portal, so no ancestor's `overflow-hidden` clips them and no `z-index` is needed to raise them.

The page's import map gives a React asset module the panel's own copy of the package, so the application's React components match the panel in both modes and in its accent, without a copy of shadcn/ui of their own. Their classes are the renderer's, so they are styled with or without a custom theme. [React components](plugins.md#react-components) builds a module with UI SDK through these components. The Forge's Calendar sits on a `Card`, and a `Badge` marks each kind of event.

### CSS hooks

The panel marks its main parts with attributes whose names and places stay the same from one release to the next and under every renderer, so a theme can restyle them without depending on a renderer's markup:

| Attribute | Marks |
|---|---|
| `data-halogen-layout` | The root of the layout, around the sidebar and the page. |
| `data-halogen-navigation` | The sidebar's navigation. |
| `data-halogen-page-header` | A page's heading, with its header actions. |
| `data-halogen-table` | A table with its tabs, search, filters and pagination: a resource's list, a relation manager's, or a table widget's. |
| `data-halogen-form` | A form's grid of fields. |
| `data-halogen-chart-labels` | Each label along a [chart](#charts)'s category axis: the buckets of a trend, the groups of a partition, or the points around a radar. |

```css
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

Because The Forge's charts count back from the day the test runs, its screenshot tests hide their dates with `[data-halogen-chart-labels] { visibility: hidden }`.

## Icons

The panel draws lucide's icons, named by `halogen::Icon`, as in `Icon::Newspaper`. They track the lucide release whose icon list the schema follows, which the renderer's lucide package draws. In a few places the panel shows icons of its own choosing, each named after its place, and `icons([(IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil"))])` replaces them with other lucide icons or with icons that the application's asset module registers. The Forge gives its home dashboard's item, the first in its sidebar, the anvil from its logo.

| `IconAlias` | Place |
|---|---|
| `DashboardNavigationItem` | The [home dashboard](#the-home-page)'s item in the sidebar. |
| `SidebarGroupCollapseButton` | The chevron of a collapsible sidebar group. |
| `TopbarOpenDatabaseNotificationsButton` | The bell of the [database notifications](#database-notifications), in the bar above the page or in the sidebar. |
| `ThemeSwitcherLightButton`, `ThemeSwitcherDarkButton`, `ThemeSwitcherSystemButton` | The theme choices in the user menu. |
| `UserMenuLogoutButton` | The logout in the user menu. |
| `TablesSearchField`, `TablesFiltersTriggerButton` | A table's search field, and the button that opens its filters. |
| `CreateAction`, `ViewAction`, `EditAction`, `DeleteAction` | The built-in [actions](actions.md), on a record and on the selected records. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The actions of a [relation manager](resources.md#relation-managers). |
| `ExportAction`, `ImportAction` | A resource's [export and import](resources.md#exports-and-imports) actions. |

`Icon::custom("forge-anvil")` names an icon that an asset module registers with `registerHalogenIcon` from `@halogenhq/core/registry`. The module supplies the icon as an icon node, the format of lucide's `icon-nodes.json`: the elements of its SVG, each a tag with its attributes, on lucide's 24 by 24 grid. Since an icon node is data and not a component, every renderer draws it as it draws lucide's icons, at their size and in the color of the surrounding text. A custom icon can go wherever a lucide icon goes: a place in the table above, a navigation item or group, an action, a column, an entry or a stat. Its name is kebab-case, which the compiler checks in a `const` and the panel checks at run time everywhere else. An icon that no module registers leaves an empty, icon-sized space, and registering the same name twice throws.

The Forge's anvil is filled rather than stroked, in the color of the surrounding text, like the panel's own icons:

```js
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('forge-anvil', [
    ['path', { d: 'M4.5 7.5h15v3H15V21H9V10.5H4.5z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M6 3h12l1.5 3h-15z', fill: 'currentColor', stroke: 'none', opacity: 0.55 }],
]);
```

## Navigation

### The sidebar

The sidebar starts with the home dashboard, followed by the resources, pages and other dashboards in the order the panel registers them, sorted into the groups their `navigation_group` names. When the [home page](#the-home-page) is a URL instead of a dashboard, there is no Dashboard item. A group is a value of a type the application owns, usually an enum that derives `halogen::HasLabel`, so a misspelt group fails to compile instead of producing a stray heading. The Forge's groups are its desks, `Desk::Newsroom` through `Desk::Administration`.

`navigation_groups([..])` declares the groups in the order they appear, each a `NavigationGroup` with an optional `icon`. `collapsible()` lets a group fold under its heading, `collapsed()` starts it folded, and the browser remembers which groups each user folded. A group with an icon shows it beside its heading, and its items then show none. A group that a resource names without `navigation_groups` declaring it follows the declared ones, without an icon. Inside a group, items with a `navigation_sort` come first, lowest first. `navigation = false` keeps a resource or page out of the sidebar, while its URLs keep working.

`navigation_item(NavigationItem::new("Analytics").url(..))` links to something that is neither a resource nor a page, with an `icon`, a `group`, a `sort` and `open_url_in_new_tab()`. `visible(AdminPolicy::view_analytics)` shows the item only to users whom the policy method allows. `url_using(|user| ..)` computes the URL per user, or from a typed target, as The Forge's "New post" item does with `PostResource::url(ResourcePage::Create)`. An item without a URL fails the boot.

Badges count what waits behind an item: a resource's [navigation badge](resources.md#labels-urls-and-navigation), the `navigation_badge` of a schema or custom page, and an item's `badge(|user| async ..)`. They load after the page, so a slow count never delays it, and `Badge::tooltip` says what a badge counts.

The sidebar is a navigation landmark, with the link to the current page marked as current. On every page, the first stop of Tab is a "Skip to content" link, which moves the focus past the sidebar to the page's heading. The toggle in the bar above the page, or `Ctrl`/`⌘`+`B`, narrows the sidebar to a rail of icons, and a cookie keeps it narrow on the user's next visits. On the rail, a group with an icon turns into a single menu of its items, a badge shrinks to a dot, and `brand_logo_collapsed` replaces the logo.

`sidebar(Sidebar::new()..)` changes the sidebar's behavior: `fully_collapsible()` hides it completely rather than narrowing it, `without_collapsing()` keeps it open with no toggle, `width(..)` and `collapsed_width(..)` take CSS lengths, and `breakpoint(..)` sets the window width below which the sidebar opens over the page (see [Layout](#layout)).

### The user menu

At the foot of the sidebar, the user menu shows the user's name and avatar, the choice of theme and the logout. `user_name` shows a name other than the model's `name`, and `user_avatar` gives the URL of an image to show in place of the user's initials. `user_menu_position(UserMenuPosition::Topbar)` moves the menu into the bar above the page, and `without_user_menu()` removes it.

`user_menu_items([..])` adds a group of items above the choice of theme, one group per call, with a divider between groups. An item is a link, with an `icon`, a `color`, `open_url_in_new_tab()` and a `visible` of its own, or a typed `UserMenuAction` added with `MenuItem::action::<ClearMyDrafts>()`. Such an action runs for the user at `{panel}/user-menu/actions/{name}`, after its confirmation or its modal if it has either (see [User menu actions](actions.md#user-menu-actions)); The Forge's writers use one to clear their drafts when they start their pitches over. A [profile](#authentication-pages) page heads the menu under its navigation label, and the [translations](#languages) word the choice of theme and the logout.

Logging out clears what the browser keeps for the panel under `halogen:` in its storage: the lists' last queries, the dashboards' [remembered filters](#dashboard-filters), the tables' column layouts, the folded sidebar groups and the [recent records](#command-palette), so the next person at that browser sees none of them. The switch for single-key shortcuts in the [shortcut sheet](#keyboard-shortcuts) keeps its setting, since it belongs to the person at the keyboard and not to an account.

## Layout

In a wide window, a page's content stays centered under a bar that spans the full width. `max_content_width` caps how wide the content grows, with a `halogen::Width` from `Width::Small` (24rem) up to `Width::SevenExtraLarge` (80rem, 1280 px), the default, or `Width::Full` for no cap; [modals](actions.md#modals-and-input) take their widths from the same scale. A page can set its own width: a resource with `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument to `#[halogen::page]`, and a [custom page](plugins.md#custom-pages) with `const MAX_CONTENT_WIDTH`. The Forge gives the full window to its posts and meetups, its lists with the most columns, and to its month calendar. `simple_page_max_content_width` sets the width of the login, password reset and email verification pages, `Width::Small` by default.

All pages of the layout share one header: the page's heading with its actions next to it. Those actions belong to a resource, a [schema page](#schema-pages), a [dashboard](#more-dashboards) or a [custom page](plugins.md#header-actions); the server authorizes them for the user and the renderer draws them, whatever renders the rest of the page.

The layout adapts from a desktop down to a phone:

- Below the `lg` breakpoint (1024 px), the sidebar leaves the page and opens over it from its toggle, with a close button, so a tablet held upright gets the page at full width. `sidebar(Sidebar::new().breakpoint(Breakpoint::Md))` moves that point, with a `halogen::table::Breakpoint`, whether or not the sidebar collapses.
- The bar above the page sticks to the top while the page scrolls, and a table wider than the window scrolls sideways inside its own box.
- A heading too long for one line wraps, and the header actions drop below it when they don't fit beside it. The [breadcrumbs](#errors-and-breadcrumbs) end in an ellipsis instead of wrapping.
- Below `sm` (640 px), the breadcrumbs make way for a single link back to the first crumb that leads somewhere, such as "Back to Posts". A page header with three or more actions keeps the first as a button and folds the rest into a menu. Dialogs rise from the bottom of the screen as sheets, on a phone and in a narrow desktop window alike, toasts center along their edge, and the [database notifications](#database-notifications) drawer takes the full width of the screen.

### First paint and visits

A page paints before the renderer's script has loaded. From the props it already has, the server writes a frame of the layout into the page's HTML: the sidebar, with the brand name and the navigation the user may see, collapsed if the user left it collapsed, at the sidebar's widths and breakpoint; the bar above the page; and pulsing placeholders where the content goes. The login pages get a card of placeholders instead. The frame uses nothing but Precision's tokens, so it looks the same whichever renderer takes over. On a slow connection, the user sees the frame while the script downloads, and the page replaces it as soon as the script renders. Screen readers skip the frame, its placeholders stay still when the system asks for reduced motion, and an error page has no frame, since its layout depends on whether the panel admits the user.

After that, each visit loads only the next page's props. A sidebar link prefetches its page while the pointer rests on it, and a table row prefetches its record's page when the mouse button goes down, so a pointer that sweeps across a list starts nothing. A list's Create button paints the empty create form immediately, from the resource's form that the list already holds, while the server sends the rest, such as the header's actions, and anything the user types meanwhile stays in the form. After a visit to another page, the focus moves to that page's heading and screen readers announce its title, as after a full page load. A visit that keeps its URL, such as a sort or a save that fails validation, leaves the focus where it was.

## Command palette

`⌘K` on Apple devices, and `Ctrl+K` elsewhere, opens the command palette from any page of the panel, even while a field has the focus. Typing narrows the list, and Enter or a click runs the highlighted item. The palette lists, in this order:

- **Recent records**: the last five records whose edit or View page the user opened, newest first, each with its model's label. The browser keeps only their titles and keys, for the user who opened them, and forgets them at logout.
- **Actions**: "Create {model}" on a list whose policy lets the user create, and the page's shortcuts: the header actions that declare [key bindings](actions.md#key-bindings), and the form's save, each with its keys and disabled while it can't run.
- **Pages**: the home dashboard and the sidebar's items, under the labels of their groups. The server has already removed whatever the user may not open, so the palette never offers a resource the user can't list, and an item that opens in another tab does so from the palette too.
- **Help**: the keyboard shortcuts, a second way into the [shortcut sheet](#keyboard-shortcuts).

The filter matches loosely, on the typed letters in order instead of whole words, against each item's label and also a record's model and a page's group, so "post" finds the recent posts by their model. It narrows only what the palette lists and doesn't search the records themselves. An action run from the palette opens its modal, if it has one, after the palette closes, and the focus moves into the modal.

## Keyboard shortcuts

`?` opens the keyboard shortcut sheet. It lists, by section, the shortcuts that can run when it opens, each with its keys written the way the user's platform writes them, such as The Forge's Publish as `⌥⇧P` on a Mac and `Alt+Shift+P` elsewhere, and spelled out in full for screen readers:

- **Panel**: the keys that open the command palette and the sheet itself.
- **This page**: the page's own shortcuts, which are the header actions that declare [key bindings](actions.md#key-bindings) and, on create and edit pages, `⌘S` or `Ctrl+S`, which [saves the form](resources.md#saving-the-form). A table row's actions run on the row with the focus, so when a row has the focus as the sheet opens, the sheet lists them too, marked as row actions.
- **Rows of the table**: on a page with a table, the keys that move between rows, open the focused row's record and select it (see [Rows and selection](columns.md#rows-and-selection)).

A shortcut with `⌘`, `Ctrl` or `Alt` runs even while a field has the focus. A single-key shortcut, a character key without those modifiers, such as The Forge's `a`, which approves the focused comment, doesn't run while the user types in a field. The page's shortcuts wait while a dialog is open, and a key that the focused control handles itself, such as Escape or an arrow key in an open menu, stays with that control.

The sheet has a switch that turns off single-key shortcuts entirely, for users who dictate to the browser or hit keys by accident (WCAG 2.1.4). `?` is itself a single-key shortcut, so while they are off, the palette's Help item opens the sheet. An action bound both to a single key and to a combination keeps the combination. The browser remembers the choice across logins. The keys of a table's rows stay on, since they only act while a row has the focus.

The panel checks key bindings when it boots. Two actions on one page with the same binding fail the boot, which names both. So does an action that takes `⌘K`, `?`, or `⌘S` on a create or edit page, and a binding that the browser can't match on every keyboard (see [Key bindings](actions.md#key-bindings)). The palette and the sheet load the first time the user opens them, so a page that never shows them never downloads them.

## Errors and breadcrumbs

A user whom the panel admits sees a failed page inside the panel's layout: a record that doesn't exist (`404`), an edit page that the policy refuses (`403`), or a download that has [expired](#uploads-exports-and-imports) (`410`). The sidebar stays, the breadcrumbs lead to the sidebar item that the URL falls under, and the page shows a message for the status, which for a `403` is the policy's own message and for a `410` says what expired, with links back and to the panel's [home page](#the-home-page). Everyone else gets a standalone error page, which offers a guest the login.

### Toasts

A toast reports how a write went. It shows its status's icon, a title, a body, its actions and a close button, and a [color](actions.md#results-and-notifications) can tint its background. A response shows every toast its request sent, in order, such as a create's "Created." next to the toast of a hook that mailed the subscriber just created, and a danger toast among them is announced straight away, interrupting whatever the screen reader was saying. The application's own React components add toasts to the same stack with `toast` from `@halogenhq/react` (see [Toasts](actions.md#toasts)).

A save that fails stays on its form and shows a toast instead of an error page. So does a request that the server refuses before the panel sees it, which Inertia would otherwise show in a dialog of its own: a method the route doesn't accept (`405`), a body over the limit (`413`) or a timeout (`503`). The network's own failures have the toasts of [Drafts and network failures](#drafts-and-network-failures).

Toasts stack at the bottom of the window, at its end from `sm` up, which is the right edge in a left-to-right language, in a region that screen readers know as Notifications. `notifications_position(NotificationsPosition::TopCenter)` places them at the top or bottom edge, at its start, center or end, which follow the writing direction.

`error_notification(StatusCode::PAYLOAD_TOO_LARGE, "Too large to save", "..")` words a status's toast in the application's own terms, as The Forge does to tell its writers how large a photo may be. An error that carries a message for the user, such as a policy's refusal, keeps that message. A server error's toast only says that the save failed, unless `APP_DEBUG` is on, when it adds the error's message and the file, line and column it came from, so a developer finds it without opening a log. `without_error_notifications()` turns these toasts off, and each failure then renders as it would without them: a failed save as the error page, an expired page as the framework's `419`, and a refused request in Inertia's dialog.

### Breadcrumbs

The bar above every page holds the breadcrumbs, a trail ending at the current page; on a phone, a link back to the first crumb takes their place (see [Layout](#layout)). On an edit page, the record's crumb leads to its View page when the user may view it, and a lone crumb that would only repeat the heading is left out. `without_breadcrumbs()` removes them from every page.

## Drafts and network failures

A resource's create and edit forms keep what the user typed and hasn't saved in the page's entry of the browser's history. When the user comes back to the form through the history, with Back or Forward or from another site, the form opens with those changes under the notice "Restored unsaved changes". Its Discard button starts the form over, from the record on the edit page and from the defaults on the create page. A reload also starts the form over, since Inertia drops a page's remembered state when it reloads.

A draft never holds a password, a file upload, or a repeater or builder that holds either, so no secret goes into the history. A save forgets the draft unless it fails, and a more recent version of the record, saved by anyone, discards it. With the panel's [history encryption](security.md#history-encryption), the browser keeps the draft encrypted and a logout makes it unreadable; `without_history_encryption()` leaves it in the history as plain data.

The network's own failures are reported too:

- While the browser is offline, a banner shows under the top bar of every page, in a status region that screen readers announce.
- A visit whose page fails to load, such as from the sidebar, shows a toast whose Retry button repeats the visit.
- Any other write that the network fails, apart from a form's save, shows a toast saying that nothing was saved, without a retry, since repeating a write isn't always safe.
- A form's save that the network fails keeps everything the user typed and says "Not saved, you're offline", with a Retry button. When the browser comes back online, the form saves again by itself, once, and the [version check](resources.md#stale-saves) stops that late save from overwriting a save made in between.

A background reload, such as a widget's poll, fails silently under the banner. To keep users from leaving a form with unsaved changes by mistake, `unsaved_changes_alerts()` asks them to confirm first (see [Requests and writes](#requests-and-writes)).

## Form defaults

`form_defaults(FormDefaults::new()..)` sets how the fields of the panel's forms behave unless a field says otherwise. The defaults apply to every form that a logged-in user opens: the forms of resources and relation managers, of schema pages and the profile, of action modals, and the dashboards' filters. `FormDefaults::new()` holds the defaults that a panel without the call has, and each method changes one:

- `without_seconds()` drops the seconds from every `DateTimePicker` and `TimePicker`, so users set times to the minute. A picker's `seconds()` brings them back, and its `without_seconds()` drops them from one picker in a panel that shows them (see [Dates and times](fields.md#dates-and-times)). The Forge schedules its posts, meetups, agenda slots and issues to the minute.
- `without_trim()` keeps the whitespace at the start and end of what users type. Otherwise a `TextInput`, a `Textarea` and a `TagsInput` trim their text before the form validates it, so a value of nothing but spaces fails `required`, and the spaces around a pasted value never reach the database. A field's `trim()` and `without_trim()` override the panel, and a password is never trimmed (see [Trimming and stripping](fields.md#trimming-and-stripping)).
- `live_validation()` validates each field on the server as soon as the user leaves it after a change, through a Precognition request that writes nothing, so its error shows before the form is submitted. It applies to the forms of resources, relation managers and schema pages, while an action's modal leaves its fields to the run. A field's `without_live_validation()` leaves that field to the save, and its `live_validation()` validates a single field this way in a panel that doesn't (see [Validating as the user goes](fields.md#validating-as-the-user-goes)). The Forge only checks its two unique values as the user goes, a category's slug and a staff member's email, so it keeps the panel's default and sets those two fields individually.

A field's own modifier always beats the panel's default. A form built for a guest or outside a request takes the defaults of `FormDefaults::new()`: the login pages' forms, whose login is therefore trimmed whatever the panel sets, and any form that a test or a console command builds.

## Languages

Halogen's interface speaks English, from its `en` catalog, [`resources/lang/en.json`](../resources/lang/en.json). `translations(locale, json)` teaches it another locale, or, given `en`, rewords some of its English messages. The JSON maps catalog keys to messages, as in `{ "resources.created": "Đã tạo." }`. A key the JSON leaves out falls back to English, and a key the catalog doesn't have, such as a misspelt one, fails the boot. A plural message takes one key per CLDR category (`key.one`, `key.other`, …), as the login's wait does with `auth.throttled.one` and `auth.throttled.other`, and the `layout.direction` message, `ltr` or `rtl`, sets `<html dir>`. The Forge loads its Vietnamese with `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))`.

`locale("vi")` sets the panel's locale, `en` by default, which needs messages from Halogen or from `translations`. `locale_using(|request, user| ..)` chooses a locale per request, from the user's settings, the `Accept-Language` header or anything else in the request. When it returns `None`, or a locale without messages, the request gets the panel's locale. A regional tag without messages of its own reads its language's, so `vi-VN` reads `vi`. The Forge serves each staff member in the language they chose, and a guest in the browser's first language. The locale also formats the panel's numbers and dates, including the buckets of a chart's trend.

Halogen's catalog holds Halogen's own words. The labels in the application's builders are the application's, and a label given as text, such as `label("Starts")`, reads the same in every locale. An application in several languages keeps its words in a catalog of its own: an enum that derives `Catalog`, with one variant per key and each locale's messages as a flat JSON object, in the format of Halogen's catalogs. A variant's key is its name in snake case, unless `#[key("..")]` names another. The builders accept a variant wherever they accept a label, so the compiler checks every key, and the panel renders the message in the request's locale, falling back to `en`:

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

The messages usually live in files, as in `en = include_str!("../lang/newsroom/en.json")`. `.catalog::<Newsroom>()` registers the catalog, and the boot checks it against the panel's locales, `en` and those that `translations` adds. It fails when the catalog has no messages for a locale, when a locale lacks a key's message, and when the messages hold a key the enum doesn't declare, such as a misspelt one.

Fields, columns, filters, table tabs, entries, export columns and actions all accept a catalog key as their label. The application's own code reaches the same messages, in the request's locale, through a key's `Display` or its `message()`, as it reaches the labels of a `HasLabel` enum, and `message_with(&[("count", &3)])` also fills in `:name` placeholders. Labels that macros and pages take as constants, such as a resource's `model_label` or a dashboard's `TITLE`, stay as written.

## Time zones

The panel shows and reads every date and time in the panel's time zone, whatever the browser's is: the date and time columns and entries, the pickers of instants, the days that date filters compare, the hours and minutes of a chart's trend, and the timestamps that exports write. `timezone("Asia/Ho_Chi_Minh")` sets the zone by its IANA name. By default it is UTC, the zone of laravel-rust's clock, and a name missing from the zone database fails the boot. `timezone_using(|user| ..)` gives each logged-in user a zone of their own, such as one from their settings; a user without one, or with a name the database lacks, gets the panel's zone, as guests do. The Forge runs on Hanoi time, and staff who work elsewhere read times in the zone that an admin sets for them on the Staff form.

A picker of an instant reads what the user types as a time in that zone, shows the zone next to its input and sends the instant in UTC, and its `min_date` and `max_date` are days in that zone. `DateTimePicker::timezone` pins one picker to a zone of its own, as The Forge does to schedule its meetups in Hanoi time wherever the organiser is (see [Dates and times](fields.md#dates-and-times)). A date alone, from a `civil::Date` column, and a wall time, from a `civil::DateTime` column, belong to no zone and read the same everywhere. Exports write instants in ISO 8601 with the zone's offset, as in `2026-03-05T03:00:00+07:00`, and a queued export writes in the zone of the request that queued it.

The application's code reads the request's zone with `halogen::i18n::timezone()`, which is how The Forge's Calendar places each post and meetup on the right day for its user. Its React components read the zone from `useTimeZone()` in `@halogenhq/react` and pass it to `formatDate` in `@halogenhq/core`, so a moment reads as it does in the panel's own columns (see [React components](plugins.md#react-components)).

## Requests and writes

These options shape how the panel handles requests, writes and the files they leave behind.

### Writes

- `database_transactions()` runs every write in a database transaction, around the policy check, the validation, the resource's hooks, the relationship syncs and the `at_dispatch` listeners of its write events, so a failure in any of them rolls back the whole write (see [Resources](resources.md#transactions-and-write-events)).
- `resource_create_page_redirect(RedirectPage::Index)` and `resource_edit_page_redirect(..)` choose where every resource's create and edit pages go after a save, the record's edit page by default (see [After a save](resources.md#after-a-save)).
- `unsaved_changes_alerts()` asks the user to confirm before leaving a create or edit form, or an action's modal, with unsaved changes, whether by following a link, closing the tab or reloading it.

### Middleware and security

- `middleware(..)` adds the application's middleware to every route of the panel, the login pages included. It runs after Halogen's own stack, so it can read the request's CSP nonce. `auth_middleware(..)` adds middleware to the routes of logged-in users only. The Forge uses the two to have browsers revalidate every page of the panel and never store a logged-in user's page.
- `content_security_policy(|csp| ..)` loosens or tunes the panel's strict Content Security Policy: `csp.add(Directive::ImgSrc, ["https://cdn.example.com"])` lets images load from a CDN of avatars, and `csp.report_to_panel()`, as The Forge calls it, logs whatever the policy refuses (see [Security](security.md#content-security-policy)).
- `without_history_encryption()` leaves the pages in the browser's history unencrypted, and with them the forms' [drafts](#drafts-and-network-failures), which a panel served over plain HTTP needs (see [Security](security.md#history-encryption)).

### Uploads, exports and imports

- `max_pending_upload_bytes(64 * 1024 * 1024)` limits the bytes of uploads that a single user may have waiting for a save (see [Security](security.md#file-uploads-and-rich-editor-attachments)).
- `files_disk("local")` names the private disk for the panel's own files, which are the uploads waiting for a save and the files of exports and imports, in place of the default disk. `allow_public_files_disk()` accepts a public disk (see [Security](security.md#exports-and-imports)).
- `exports_retention(2.days())` keeps the files of queued exports and imports for that long instead of a week: the downloads their notifications link to and the rows an import failed on. Once a file is older, its link answers `410` with a page saying that the file expired after so many days and that running the export or the import again makes another, even if the scheduled [`halogen:prune`](deployment.md#uploads-and-files) hasn't deleted it yet. The span counts days of 24 hours or shorter units: one that counts months or years, whose length varies, or one that isn't positive, panics while the panel is built. The Forge's mailing service collects a workbook of readers' addresses on the day it is exported, so The Forge keeps the files for two days.

## Dashboards

A dashboard is a page of [widgets](#widgets) laid out in a grid, under the panel's layout like every other page: it has an item in the sidebar, a policy that decides who opens it, actions in its header, and, if it wants one, a form of filters that its widgets read. A panel has as many dashboards as it needs. Each is a type of the application that implements two traits, `PanelPage`, which names its user model and its slug, and `Dashboard`, which describes the page, and `.dashboard::<AdminDashboard>()` registers it. The dashboard with an empty slug is the panel's [home page](#the-home-page), at the panel's own path; any other lives at `{panel}/{slug}`.

`halogen:install` writes a home dashboard with no widgets and no filters into `src/admin/dashboard.rs` and registers it, so a panel starts with a home page, and `make:halogen-widget` adds each widget it writes to that dashboard (see [Writing a widget](#writing-a-widget)). The Forge's home dashboard is the editor-in-chief's morning:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{DateRangePicker, Form, Select};
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};
use laravel::time::ToSpan;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::widgets::{AudienceOverview, NewSubscribers, PendingComments, PostsByCategory, WriterFees};
use crate::models::{Category, CategoryPolicy, PostPolicy, SubscriberPolicy, User};

pub struct AdminDashboard;

impl PanelPage for AdminDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for AdminDashboard {
    type Filters = DashboardFilters;

    // The editor-in-chief looks at the same days and section each morning.
    const SHOULD_PERSIST_FILTERS: bool = true;

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.columns(2).components((
            DateRangePicker::new(DashboardFilters::from, DashboardFilters::to).label("Days"),
            Select::relationship(DashboardFilters::category_id, Category::name)
                .label("Section")
                .placeholder("Every section")
                .visible_to(CategoryPolicy::view_any),
        ))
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
            .add::<PostsByCategory>()
            // Comments arrive while the moderators work through the queue.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
    }
}
# fn main() {}
```

`fn widgets` is the one function a dashboard must write: it lists the widgets in the order they show, `add` taking a widget as it is and `add_with` setting its options, here who may see a widget, whether it comes with the page, how long its data is cached, how often it reloads and how tall it stands while it loads (see [Placement and loading](#placement-and-loading)). Listing one widget twice panics while the panel is built. The widgets lay out in two columns from the `md` breakpoint up, unless `fn columns()` gives the grid another number. `type Filters` and `fn filters` declare and lay out the [filters](#dashboard-filters); a dashboard without filters declares `type Filters = ()` and leaves `fn filters` out.

A dashboard shows every widget it lists, so the boot fails when one of them is placed on a resource's page with `on`, which belongs to a resource's own widgets. It fails too when a dashboard's slug is already a resource's, a page's or one of the panel's own paths, when a field of its filters or one of its header actions has an empty label, and when two of its header actions share a [key binding](actions.md#key-bindings).

### The home page

The panel's own path, `/admin`, opens its home page, and a dashboard whose `SLUG` is empty is that page. It heads the sidebar as the item "Dashboard", in the user's language and with the `DashboardNavigationItem` [icon](#icons), and its heading and browser tab read "Dashboard" unless `const TITLE` names it otherwise. The panel's logo leads to it, and so does the link home on an error page. The Forge opens on its home dashboard, shown above.

A panel whose users begin their day somewhere else, such as in a list, sends its path there with `home_url("/admin/posts")` in place of a home dashboard. The path then redirects to that URL, the logo and the error pages lead there, and the sidebar has no Dashboard item. The URL can be any path or address, and like the panel's other paths it may come from the configuration. A panel has one or the other: the boot fails when two dashboards both have an empty slug, and when a home dashboard and `home_url` both claim the path. At the path of a panel with neither, the user finds links to the pages they may open.

### More dashboards

Every dashboard with a slug of its own lives at `{panel}/{slug}`, with its own item in the sidebar, which `Dashboard`'s constants describe:

- `TITLE` is the dashboard's heading and the title of its browser tab. Such a dashboard needs one, and the boot fails without it.
- `NAVIGATION_LABEL` labels its item, with the title unless set, and `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT` place it as a resource's do. `SHOULD_REGISTER_NAVIGATION = false` leaves it out of the sidebar, while its URL keeps working.

`fn authorize(user)` decides who may open the dashboard, usually through a policy method; unless it is implemented, everyone the panel admits may. A user it refuses sees neither its sidebar item nor its entry in the command palette, and opening its URL answers `403` with the refusal's message. `fn header_actions` lists the [page actions](actions.md#page-actions) beside its heading, as a schema page's does: `actions.add::<RemoveBouncedReaders>()`, where the action implements `PageAction<AudienceDashboard>`. Each runs at `POST {panel}/{slug}/actions/{action}`, under the dashboard's `authorize` as well as the action's own.

The Forge's community team works from a dashboard of its own at `/admin/audience`, the first item of the Audience desk, open to those who may list the readers. It charts the readers who joined each day and lists the comments waiting for a moderator, keeps its days behind a Filters button in its header, and offers "Remove bounced readers", which clears out the readers whose address bounced:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{DateRangePicker, Form};
use halogen::widgets::{Breakpoint, Widgets};
use halogen::{Dashboard, HasLabel, Icon, PanelPage};
use laravel::auth::Access;
use laravel::time::ToSpan;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::navigation::Desk;
use crate::admin::widgets::{NewSubscribers, PendingComments};
use crate::models::{SubscriberPolicy, User};

pub struct AudienceDashboard;

impl PanelPage for AudienceDashboard {
    type User = User;
    const SLUG: &'static str = "audience";
}

impl Dashboard for AudienceDashboard {
    type Filters = DashboardFilters;

    const TITLE: Option<&'static str> = Some("Audience");
    const NAVIGATION_LABEL: Option<&'static str> = Some("Overview");
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = Some(&Desk::Audience);
    const NAVIGATION_SORT: Option<i32> = Some(0);
    const HAS_FILTERS_IN_MODAL: bool = true;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::view_any(user))
    }

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components((DateRangePicker::new(DashboardFilters::from, DashboardFilters::to).label("Days"),))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            // A phone leaves the daily chart out, where its thirty days would be too narrow to read.
            .add_with::<NewSubscribers>(|widget| widget.cache(10.minutes(), 1.hour()).visible_from(Breakpoint::Md))
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
    }
}
# fn main() {}
```

### Dashboard filters

A dashboard's filters are a struct that derives `halogen::Input`, like an action's input, and `type Filters` names it. The Forge's dashboards share one, which narrows their charts to a range of days and, on the home dashboard, to one section of the magazine:

```rust
use laravel::time::civil;
use serde::{Deserialize, Serialize};

/// What the dashboards' widgets count, from the query string, as `filters[from]=2026-11-01`.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today, unless set.
    pub to: Option<civil::Date>,
    /// The section whose posts the charts count, by subsection: every section, unless set.
    pub category_id: Option<i64>,
}
# fn main() {}
```

`fn filters` lays out their form over that struct, the way a schema page lays out its own, and the form follows the panel's [form defaults](#form-defaults). The values travel in the query string, as `filters[from]`, so a filtered dashboard is a link that can be shared. On every request, before any widget runs, the values are validated against the fields' rules, which also fill in the defaults. Invalid filters show their errors on the form, and the widgets read the defaults in their place.

A dashboard lists only widgets whose own `type Filters` is its struct, so the compiler sees to it that each of them reads the filters the dashboard sets; a widget with `()` belongs on a dashboard without filters or on a resource's page. Dashboards that share one struct of filters can share their widgets too, as The Forge's two dashboards share their chart of new subscribers and their queue of pending comments.

A relationship select among the filters offers the records of its related model's resource, under that resource's query scope and policy, just as a resource's form does: The Forge's Section lists the categories the user may see, and a user who may not list them doesn't see the filter at all. The options load from the dashboard's own `{dashboard}/fields/{field}/options`, which also serves a select whose options follow another filter, and the form shows the chosen record's label from the first paint.

Two constants change how the form behaves:

- `SHOULD_PERSIST_FILTERS = true` has the browser remember the filters each user applied last, as a list remembers its query. A visit without filters in its query string, such as from the sidebar, returns to them, while a link that sets filters shows those, and clearing the filters forgets them. The browser also forgets them at logout.
- `HAS_FILTERS_IN_MODAL = true` moves the form into a modal behind a Filters button in the dashboard's header, which counts the filters that apply, instead of showing it above the widgets.

The filters run on no table and only reach the dashboard's widgets, so the boot refuses what only a resource's or a schema page's form can do: a relationship select whose model has no resource in the panel, or whose related model the builder can't tell, a `unique` rule, which needs a table, an `after_state_updated`, which only a resource's create and edit forms send their state for, and a form action that runs on the server. It also fails when the fields of the filters read one another in a cycle.

## Widgets

A widget is a type that implements `Widget`, and it shows on a dashboard or above or below a resource's pages. Its `Content` is the kind of thing it shows, and its `content` builds that from a `Context`: `user()` is the user who sees it, `filters()` the dashboard's validated filters, and on a resource's page `table_query()` is the list's query and `record_key()` the record's key, with `page()` telling which page it is. `HEADING` and `DESCRIPTION` give the widget a title and a line under it. `fn heading(context)` computes the heading instead, for the user and the filters, such as one that names the days the widget counts, or The Forge's chart of published posts, which reads "by section", or "by subsection" once a section is chosen; it runs with the page, before the content does.

A widget counts only what its user may see. `context.scope::<Post>(Post::query())` narrows a query to the records the user may list on the posts resource, through that resource's `query` function, and a model without a resource in the panel keeps its query as it is.

| Content | Shows |
|---|---|
| `StatsOverviewWidget::new([..])` | Figures side by side (see [Stats](#stats)). |
| `ChartWidget::line()`, `bar()`, `area()`, `pie()`, `doughnut()`, `polar_area()`, `radar()`, `scatter()`, `bubble()` | A chart of values, a trend or a partition (see [Charts](#charts)). |
| `TableWidget::<CommentResource>::new()` | A resource's table, with its record actions if the widget offers them (see [Table widgets](#table-widgets)). |
| A struct that implements `CustomWidget` | A component of the application's asset module, rendered with the struct as its `data` (see [Plugins](plugins.md#custom-fields-columns-and-entries)). |

A widget is known by its name, its type's name in kebab case, such as `pending-comments` for `PendingComments`, under which the query string keeps its own state.

### Writing a widget

`laravel make:halogen-widget PostsOverview` writes a stats overview into `src/admin/widgets`, `--chart` a line chart, and `--table --resource PostResource` a table of that resource's records. `--model Post` starts a stats overview or a chart from a model: the stats count its records with `Stat::count::<Post>()`, and the chart is a trend of the records created on each of the last 30 days, by the model's `created_at` or else its first timestamp. The generator adds the widget to the list of the home dashboard in `src/admin/dashboard.rs`, as `halogen:install` wrote it, and `--without-dashboard` leaves it out, for a resource's page or another dashboard.

### Placement and loading

Before any of a widget's queries runs, the panel authorizes the widget for the user. Each widget's data is a page prop of its own, which the page requests right after it renders, or for a [chart](#charts) once it scrolls into view, so a slow widget holds up no other, and a widget that fails shows its error in its own place while the rest of the page renders. `add_with` sets a widget's options:

| Option | Does |
|---|---|
| `can_view(PostPolicy::view_fee)` | Shows the widget only to users whom the policy method allows. Anyone else neither sees it nor receives its data, and its content never runs for them; every reload of its data checks again. |
| `eager()` | Sends its data with the page itself instead of right after it. |
| `poll(Duration::from_secs(30))` | Reloads its data at that interval for as long as the page stays open, pausing while a save is in flight. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, and after that, until the second, shown while it is computed again in the background. The cache key holds the widget, the filters, the table query or record, and the user. |
| `column_span(2)`, `column_span_full()` | How many of the grid's columns it covers. A stats overview and a table cover them all unless set, and a chart or a custom widget one. |
| `visible_from(Breakpoint::Md)` | Shows the widget from that breakpoint up, so a narrower window, such as a phone's, leaves it out of the grid. `Breakpoint` is in `halogen::widgets`. |
| `placeholder_height(320)` | Holds its place at that many pixels while its data loads, instead of at its kind's height, so the page doesn't shift when the data arrives. |
| `on(WidgetPage::Index)` | Shows a resource's widget on that page alone (see below). |

A resource's pages hold widgets as well: `header_widgets` lists those above its list and record pages, and `footer_widgets` those below (see [Defining a resource](resources.md#defining-a-resource)). Each shows on the list and on every record's edit and View pages unless `on(WidgetPage::Index)`, `on(WidgetPage::Edit)` or `on(WidgetPage::View)` places it, called once for each page that shows it. The other pages neither show the widget nor compute its data, nor load its code. On the list, the widget reads the table's query, and on a record's page, the record's key. One widget in both the header and the footer of a page that shows both fails the boot. The Forge's posts list opens with the posts published each week, which a post's own pages leave out, its subscribers list with the audience's growth, and only a venue's View page with the meetups the venue has held.

### Stats

A stats overview lines its figures up side by side, each a `Stat` with a label and a value: a number, which the renderer writes in the page's locale, or a text. `Stat::new("Uptime", "99.9%")` takes a value that the application computed. `Stat::count::<Post>()` counts the model's records under the model's name in plural, as the resource's navigation item has it: "Subscribers" for `Subscriber`. `Stat::sum(Post::fee)`, `avg`, `min` and `max` aggregate a numeric column under the column's name, and a sum of no records is `0`. `query(..)` aggregates the records of a query instead of all the model's, `label(..)` names the figure otherwise, and awaiting the stat runs the query.

A stat takes these options:

- `icon(Icon::Users)` puts an icon beside its label.
- `url(..)` turns the whole card into a link to the records it counts. `ListUrl::<CommentResource>::new().tab("pending").url()?` builds the URL of a resource's list, typed by the resource, opening on a tab and with `filter(Comment::status, ..)` or `filter_named("mine", true)` set.
- `description` and `description_icon` add a line under the value, and `chart([..])` a sparkline of its trend, such as a `Trend`'s values.
- `color` colors the description and the sparkline, and `description_color` and `chart_color` color one of them apart.
- `money("VND")` writes the value as an amount of money in that currency, an ISO 4217 code, in the viewer's locale; a code that isn't three letters panics.
- `compare_previous(Subscriber::created_at, 30)` aggregates the records dated within the last 30 days by that column, does the same over the 30 days before them, and shows the change under the value, as "+12% vs the previous 30 days", in the success color when it rose and the danger color when it fell. With nothing to compare against, such as no records in the earlier days, the stat shows no change.

The Forge's morning figures send a moderator to the Pending tab of the moderation queue, and show an editor how the audience grew:

```rust
# use app::*;
use halogen::widgets::{Context, Interval, ListUrl, Stat, StatsOverviewWidget, Trend, Widget};
use halogen::{Color, Icon};

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentStatus, Subscriber, SubscriberStatus, User};

/// The readers who subscribed over the last 30 days, and the comments waiting for a moderator.
pub struct MorningFigures;

impl Widget for MorningFigures {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let subscribed = || Subscriber::query().filter(Subscriber::status.eq(SubscriberStatus::Subscribed));
        let days = Trend::count(subscribed(), Subscriber::created_at)
            .per(Interval::Day)
            .last(30)
            .await?;
        Ok(StatsOverviewWidget::new([
            Stat::count::<Subscriber>()
                .query(subscribed())
                .label("New subscribers")
                .compare_previous(Subscriber::created_at, 30)
                .await?
                .icon(Icon::Users)
                .color(Color::Success)
                .chart(days.iter().map(|day| day.aggregate)),
            Stat::count::<Comment>()
                .query(Comment::query().filter(Comment::status.eq(CommentStatus::Pending)))
                .label("Pending comments")
                .await?
                .icon(Icon::MessageSquare)
                .url(ListUrl::<CommentResource>::new().tab("pending").url()?),
        ]))
    }
}
# fn main() {}
```

When an overview has no stats, its `empty_state` shows in their place: `EmptyState::new("No meetups held yet")` with a `description`, an `icon` and an `action("Plan a meetup", url)`, a link to the page where the data comes from. The Forge's venue page shows one until the venue has held a meetup, with the link for those who may plan one. Without an empty state, an overview with no stats shows nothing.

Because stats compute their own figures, a figure can come from any query, as The Forge's writer fees do:

```rust
# use app::*;
use halogen::Color;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use laravel::time::today;

use crate::models::{Post, User};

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
# fn main() {}
```

### Charts

A chart's kind decides how it draws its datasets:

- A line, bar or area chart draws each dataset's values along the chart's `labels`, one value per label.
- A pie, doughnut or polar area chart draws its first dataset as slices. In a polar area, the slices share the circle equally, and each reaches out as far as its value.
- A radar chart draws each dataset's values around a center, one spoke per label.
- A scatter chart draws the points of `Dataset::points("Talks", [(20.0, 40.0)])`, and a bubble chart the points of `Dataset::bubbles("Talks", [(20.0, 40.0, 3.0)])`, each as large as its third value.

`labels([..])` sets the chart's labels and `dataset(Dataset::new("Posts", [3.0, 5.0]))` adds a dataset's values, while a trend or a partition supplies both at once. `color(Color::Info)` gives a dataset its color, and datasets without one take the colors of the panel's chart palette in turn, each at a contrast of 3:1 against a card in light and dark mode. Under the drawing, "Show the data" opens the chart's values as a table, which is what assistive technology reads, since the drawing itself is hidden from it.

A chart requests its data once it scrolls into view rather than right after the page renders, and the chart's code loads along with it, so a chart below the fold costs neither a query nor a download until the user reaches it. An `eager()` chart comes with the page.

#### Trends

A trend aggregates a model's records per bucket of a date column: `Trend::count(query, Post::published_at)` counts them, and `sum`, `avg`, `min` and `max` take the column to aggregate after the date. `per(..)` sets the bucket, `Interval::Minute`, `Hour`, `Day`, `Week`, `Month` or `Year`, a day by default. `last(8)` covers the last eight buckets, the current one included, and `between(from, to)` the buckets of the rows dated from one day through the other; without either, the last 30. Every bucket in the range has a value, `0` when it has no records, so the chart's labels are evenly spaced.

The buckets follow the date column's time in UTC, as laravel-rust stores it, and a trend reads the same on PostgreSQL, MySQL, MariaDB and SQLite. A week starts on Monday, as ISO 8601 weeks do, unless `week_starts_on(Weekday::Sunday)` names another day.

`chart.trend("Posts", &weeks)` adds a trend's values as a dataset and its buckets as the chart's labels. The renderer writes each bucket in the page's locale: a day or a week by its first day, as "Nov 30", a month as "Dec 2026" and a year as "2026", in UTC like the bucket itself, and an hour or a minute in the user's [time zone](#time-zones). The bucket still in progress, such as this week, shows as a lighter bar or a hollow point, and as "Nov 30, 2026 (so far)" in the table, so a week cut short doesn't read as a drop. A chart of several trends over one range stacks them with `stacked()`, as The Forge's posts list does with the posts each section published each week:

```rust
# use app::*;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};

use crate::models::{Category, Post, User};

/// The posts published in each of the last eight weeks, stacked by section.
pub struct WeeklyPosts;

impl Widget for WeeklyPosts {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published per week");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let posts = context.scope::<Post>(Post::query()).filter(Post::published.eq(true));
        let sections = Category::query()
            .filter(Category::parent_id.is_null())
            .order_by(Category::name.asc())
            .get()
            .await?;
        let mut chart = ChartWidget::bar().stacked();
        for section in sections {
            let weeks = Trend::count(posts.clone().filter(Post::category_id.eq(section.id)), Post::published_at)
                .per(Interval::Week)
                .last(8)
                .await?;
            chart = chart.trend(section.name, &weeks);
        }
        Ok(chart)
    }
}
# fn main() {}
```

#### Partitions

A partition aggregates a model's records per related record, in one `GROUP BY` that joins the related model for the groups' labels: `Partition::count(posts, Post::category_id).labels(Category::name).await?`. It groups by a foreign key, the column a relationship select writes, and `labels` takes a text column of the model whose key that column holds, so a label from any other model fails to compile. The groups come in the order of their labels, and a record without a related one is left out. `sum`, `avg`, `min` and `max` take the column to aggregate after the foreign key, and `chart.partition("Posts", &sections)` adds the groups as a dataset under their labels. The Forge's home dashboard counts the published posts of each section, or of each subsection once its Section filter names one:

```rust
# use app::*;
use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::models::{Category, Post, User};

/// The published posts of each section.
pub struct SectionShare;

impl Widget for SectionShare {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Published posts by section");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let posts = context.scope::<Post>(Post::query()).filter(Post::published.eq(true));
        let sections = Partition::count(posts, Post::category_id).labels(Category::name).await?;
        Ok(ChartWidget::doughnut().partition("Posts", &sections))
    }
}
# fn main() {}
```

#### Chart options

- `stacked()` stacks the datasets' values on one another, as the parts of a whole.
- `horizontal()` turns a bar chart on its side, with the labels down the side.
- `y_axis(format)` writes the value axis's numbers, and the values in the tooltip and the table, with a `halogen::schema::NumberFormat`, such as an amount of money in a currency or in its short form.
- `max_height(240)` lets the drawing grow no taller than that many pixels.
- `collapsible()` lets the viewer hide the drawing under the chart's heading and show it again.
- `curve(Curve::Smooth)` joins a line's or an area's values with a curve, and `Curve::Step` with steps. By default values join with straight lines, as counts need, since a curve suggests values between them that never happened.
- `empty_state(EmptyState::new(..))` shows in place of a chart without values, as a stats overview's does; without one, the chart says it has no data to show.

#### A chart's filter

A chart can offer a choice above its drawing, such as how far back it reaches. The choices are a type of the application, an enum that derives `HasLabel` and `HasOptions` and has a `Default`. `context.chart_filter::<Period>()` reads the option the viewer picked, or the default when they picked none or one the type doesn't have, and `filter(&period)` offers the options with that one picked. The query string carries the pick under the widget's name, as `growth[filter]=yearly` for the chart below, and picking another option reloads that chart alone, once any save in flight has finished:

```rust
# use app::*;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use serde::{Deserialize, Serialize};

use crate::models::{Subscriber, User};

/// The readers who subscribed each month of the last year, or each year of the last ten.
pub struct Growth;

/// How far back the growth goes.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    #[label("Last 12 months")]
    LastYear,
    #[label("By year")]
    Yearly,
}

impl Widget for Growth {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Audience growth");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let period = context.chart_filter::<Period>();
        let subscribers = Trend::count(Subscriber::query(), Subscriber::created_at);
        let buckets = match period {
            Period::LastYear => subscribers.per(Interval::Month).last(12),
            Period::Yearly => subscribers.per(Interval::Year).last(10),
        }
        .await?;
        Ok(ChartWidget::area().trend("Subscribers", &buckets).filter(&period))
    }
}
# fn main() {}
```

### Table widgets

`TableWidget::<CommentResource>::new()` shows a resource's table, authorized by the resource's `view_any`, so only a user who may list the records sees it, and narrowed to the records of the resource's scope for that user. The widget's heading heads the table, which pages as the resource's list does: by numbered pages, or by cursor with previous and next for a list that [pages by cursor](columns.md#pages-without-a-count) or scrolls infinitely, since a widget never scrolls on its own. Its search, sort, filters and page live in the query string under the widget's name, as `pending-comments[cursor]=..` or `latest-posts[page]=2`, apart from the page's own table and other widgets' tables, and each of them reloads that widget alone. The widget's content sets what a query string that sets nothing reads, and narrows the table:

- `columns((Comment::body, Comment::created_at))` shows only those columns of the table, in that order; a column the table hides from the user stays hidden.
- `query(|query| query.filter(..))` narrows the records within the resource's scope, and the table's search, filters and sort apply within them. The closure captures whatever it reads of the widget's context.
- `filter(TAB, "pending")` sets one of the table's filters, or its tab, unless the query string sets the table's filters, and `default_sort(Comment::created_at, SortDirection::Desc)` sorts it.
- `per_page(10)` shows a page size, which must be one that the resource's table offers.
- `limit(5)` shows the first five records of the sort with no pager, and `without_pagination()` the first page at the table's size, with no pager.
- `with_actions()` offers the table's record actions on each row. They run, and are authorized, as they are on the resource's list, and their modals open over the dashboard.

The Forge's moderators approve comments from the dashboard just as from the moderation queue, and page through them by cursor as the queue scrolls:

```rust
# use app::*;
use halogen::table::{SortDirection, TAB};
use halogen::widgets::{Context, TableWidget, Widget};

use crate::admin::resources::CommentResource;
use crate::models::{Comment, User};

/// The comments waiting for a moderator, newest first, with the queue's row actions.
pub struct ModerationQueue;

impl Widget for ModerationQueue {
    type User = User;
    type Filters = ();
    type Content = TableWidget<CommentResource>;

    const HEADING: Option<&'static str> = Some("Pending comments");

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<TableWidget<CommentResource>> {
        Ok(TableWidget::new()
            .filter(TAB, "pending")
            .default_sort(Comment::created_at, SortDirection::Desc)
            .with_actions())
    }
}
# fn main() {}
```

## Schema pages

Not every page edits a resource's records. A schema page belongs to no resource, and Rust lays it out with the fields and layouts of a resource's form, as The Forge's Settings page edits the magazine's settings. `#[halogen::page]` turns an `impl` block with a `components` function into a page, and `.page::<SettingsPage>()` registers it:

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

The page lives at `{panel}/{slug}`, here `{panel}/settings`. The sidebar shows it to users whom its policy method allows, and anyone else who opens it gets a `403`. The `impl` block may define:

- `components`, the only function it must define, which lays out the form over the page's data: a struct that derives `halogen::Input`, or `()` for a page with no data.
- `mount(user)`, sync or `async`, which loads the data the form opens with; without it, the form opens on its fields' defaults.
- `submit(user, data)`, sync or `async`, which receives the data once it passes the fields' rules, with the value from `mount` in any field the user may not change. It returns an [`ActionResult`](actions.md#results-and-notifications): `ActionResult::none()` stays on the page with the toast "Saved.", a result with a toast of its own shows that toast instead, and a result with a `redirect` goes there. A client error, such as `laravel::abort_with(409, "..")`, shows its message in a danger toast and keeps what the user typed. Without `submit`, the page shows its form read-only.
- `header_actions`, the [page actions](actions.md#page-actions) beside the page's heading.
- `navigation_badge(user)`, sync or `async`, which puts a badge on the page's sidebar item.

A page with a `submit` can hold [form actions](actions.md#form-actions) in its form, such as The Forge's "Send a test email" beside the contact address. The macro requires `policy`, and also accepts `user`, `slug`, `title`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation = false` and `max_content_width` (see [Layout](#layout)). By default, the slug and the title come from the type's name without `Page`. `laravel make:halogen-page Settings` writes a schema page.

A schema page needs no frontend code from the application, so it renders the same under every renderer. A page that a form can't express, such as The Forge's month calendar of posts and meetups, is a [custom page](plugins.md#custom-pages) instead, whose content a component of the renderer or a custom element renders. A custom page lists its header actions like a schema page and a dashboard, with the same `PageAction` types, and the layout draws them in the same header (see [Header actions](plugins.md#header-actions)).

## Database notifications

Database notifications are messages that wait for a user until they read them, such as the news that an editor published their post. `database_notifications::<DatabaseNotification>()` stores them in a table of the application and puts a bell with the unread count in the bar above the page. `laravel halogen:install --notifications` writes the model, marked `#[halogen::database_notification]`, and the migration of its table. `send_to_database` then delivers any [notification](actions.md#results-and-notifications) to a user:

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

The bell opens a drawer of the user's notifications, newest first, which loads 20 at a time as the user scrolls. In it, users mark each notification read or unread or remove it, and mark them all read or clear them all. Below `sm`, the drawer takes the full width of the screen, and a long word, such as a URL in a title, breaks instead of widening it.

A notification's actions behave in the drawer as they do in a toast: a link opens its URL, and `NotificationAction::run` runs a record action through that action's own endpoint, policy and throttle (see [Results and notifications](actions.md#results-and-notifications)). `mark_as_read()` and `mark_as_unread()` mark the notification first and only then open the URL or send the run, so leaving the page can't cut the mark short; a link that opens in another tab goes at once. Choosing a link closes the drawer, and so does a run whose action says `close()`.

A notification sent inside a write's transaction is stored only if the write commits. Queued exports and imports tell their user that they finished the same way, with a link to the file, which works for the panel's [exports retention](#uploads-exports-and-imports). [Testing](testing.md#database-notifications) shows how a test asserts on the notifications it sends.

The bell refreshes its count every 30 seconds. `database_notifications_polling_interval` sets another interval, and `without_database_notifications_polling()` refreshes the count only as pages load. A store that fails to count, as when its table is missing, is reported through Laravel for Rust's error reporting, and the pages render without the bell instead of failing; [`halogen:doctor`](deployment.md#checking-a-release) names the missing table.

`database_notifications_position(DatabaseNotificationsPosition::Sidebar)` moves the bell from the bar above the page into the sidebar, above the user menu, with the unread count beside it; a collapsed sidebar shows the bell alone, and its label still gives the count. The application's own components open the drawer as the bell does, with `openDatabaseNotifications()` from `@halogenhq/core`, such as from a widget that says something is waiting there.

## Saved views

A saved view is a list's state that a user keeps under a name and returns to from the list's Views menu, such as a moderator's "My spam sweep" of the comments or an editor's "This week's tutorials" of the posts. `saved_views::<SavedView>()` stores them in a table of the application and gives every list of the panel its Views menu, beside the column manager. `laravel halogen:install --saved-views` writes the model, marked `#[halogen::saved_view(user = User)]`, and the migration of its table: a ULID key, the user's key with a foreign key that cascades on delete, the panel's path, the resource's slug, the name, the state as JSON, whether the view is shared and whether it is the user's default, and the timestamps, under an index of the panel, the resource and the user.

A view keeps what the list's URL holds, which is its search, column searches, filters, sort, group, tab and page size, without the page, and the [layout](columns.md#the-viewers-layout) of the table's columns: their visibility, order, pins and widths, and the rows' density. Applying a view writes its query to the URL, as any change of the list does, so the address still shows what the list holds and a link to it opens the same list. A view's state goes through the table's whitelist as it is saved and each time it is applied: a view that names a filter, a column, a sort, a group or a tab that the table no longer has applies without it, and one whose filters are all gone still keeps the table's default filters off.

The menu lists the user's own views first and then those that the team shares with them, each in name order, and marks the view that the list shows. From it, a user saves the list as a view, and saves the list into one of their own, renames it, deletes it, shares it or stops sharing it, and makes it their default or stops. A view that someone else shares, they apply or save a copy of, which is theirs. Every change is filtered by the user's key, so another user's view, shared or not, answers a `404` to a change. The menu loads in a chunk of its own with the first list that shows it, and each change waits until no other request is in flight, so its toast isn't lost to another response.

A user has at most one default view of a list, and marking another takes its place. A visit to the list without a query, from the sidebar, the command palette or a bookmark of the bare list, goes to the default view's query, ahead of the query that the browser remembers. The list's own visits, as when the user clears its search, stay where they are, so a list whose query the user clears stays cleared.

Sharing a view takes the resource's policy's `share_views`, which the policy may leave out: without it, nobody shares a view of the list, and with it, users whom `view_any` and `share_views` both allow share theirs with every user of the panel. At The Forge, editors share their views of the posts with the newsroom:

```rust
# use app::*;
use laravel::auth::policy;

use crate::models::User;

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    /// Editors share their views of the posts with the newsroom.
    pub fn share_views(user: &User) -> bool {
        user.role.can_edit()
    }
}
# fn main() {}
```

A list whose state nobody returns to, or whose searches are private in themselves, calls `.without_saved_views()` on its table and shows no Views menu, and its views' endpoints answer a `404`: The Forge's staff look subscribers up by email address, which no view keeps. The views' endpoints are `POST {panel}/{resource}/saved-views`, and `PATCH` and `DELETE {panel}/{resource}/saved-views/{id}`, behind the list's own `view_any`. [`halogen:doctor`](deployment.md#checking-a-release) names a missing table, and [Testing](testing.md#saved-views) shows how a test saves, changes and applies views.

## Reference

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Admits the users whom the policy method allows (see [Introduction](#introduction)). |
| `path("/backoffice")` | Mounts the panel somewhere other than `/admin`. |
| `renderer::<React>()` | Chooses the [renderer](#the-renderer) that draws the panel, which every panel needs. |
| `login`, `without_login`, `login_rate_limit`, `password_reset`, `password_reset_pages`, `email_verification`, `profile` | [Authentication pages](#authentication-pages). |
| `login_route_slug`, `request_password_reset_route_slug`, `reset_password_route_slug`, `without_revealable_passwords` | The [paths and passwords](#paths-and-passwords) of the authentication pages. |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest` | [Branding](#branding-and-theme). |
| `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode` | The [theme](#branding-and-theme): brand colors, fonts, and light and dark mode. |
| `theme` | Loads the application's [custom theme](#custom-theme) in place of the renderer's stylesheet. |
| `icons` | Replaces the panel's own [icons](#icons). |
| `navigation_groups`, `navigation_item`, `sidebar`, `user_menu_items`, `user_menu_position`, `without_user_menu`, `user_name`, `user_avatar` | [Navigation](#navigation). |
| `max_content_width`, `simple_page_max_content_width` | The [layout](#layout). |
| `notifications_position`, `error_notification`, `without_error_notifications`, `without_breadcrumbs` | [Toasts](#toasts) and [breadcrumbs](#breadcrumbs). |
| `form_defaults` | The [defaults](#form-defaults) of the fields of every form: seconds, trimming and live validation. |
| `translations`, `locale`, `locale_using`, `catalog` | [Languages](#languages). |
| `timezone`, `timezone_using` | [Time zones](#time-zones). |
| `database_transactions`, `resource_create_page_redirect`, `resource_edit_page_redirect`, `unsaved_changes_alerts` | [Writes](#writes). |
| `middleware`, `auth_middleware`, `content_security_policy`, `without_history_encryption` | [Middleware and security](#middleware-and-security). |
| `max_pending_upload_bytes`, `files_disk`, `allow_public_files_disk`, `exports_retention` | [Uploads, exports and imports](#uploads-exports-and-imports). |
| `dashboard::<AdminDashboard>()` | Adds a [dashboard](#dashboards) with its [widgets](#widgets), which is the home page when its slug is empty. |
| `home_url` | Sends the panel's path and its logo to a URL, for a panel without a home dashboard (see [The home page](#the-home-page)). |
| `resource::<PostResource>()` | Adds a [resource](resources.md), in the order the sidebar lists them. |
| `page`, `custom_page` | Adds a [schema page](#schema-pages) or a [custom page](plugins.md#custom-pages). |
| `database_notifications`, `database_notifications_polling_interval`, `without_database_notifications_polling`, `database_notifications_position` | [Database notifications](#database-notifications). |
| `saved_views::<SavedView>()` | Gives every list a Views menu of the users' [saved views](#saved-views). |
| `asset_module`, `render_hook`, `plugin::<Redirects>()` | Loads an [asset module](plugins.md#asset-modules), renders a component in a [render hook](plugins.md#render-hooks), and registers a [plugin](plugins.md#writing-a-plugin). |
| `readiness_route` | Answers a deploy's [readiness probe](deployment.md#checking-a-release) at `{panel}/ready` with the checks of `halogen:doctor`. |

The command palette, the keyboard shortcuts, the drafts and the handling of network failures come with every panel and take no option.

When the application boots, the panel checks its renderer, resources, pages, dashboards, login pages, theme, catalogs, key bindings and plugins. If any of them has a problem, the boot fails with a list of every problem instead of serving a panel that would misbehave (see [the boot check](testing.md#the-boot-check)).
