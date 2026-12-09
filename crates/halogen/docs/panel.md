# Panel configuration

- [Introduction](#introduction)
- [The Forge's panel](#the-forges-panel)
- [Several panels](#several-panels)
- [Tenancy](#tenancy)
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
- [Realtime](#realtime)
- [Dashboards](#dashboards)
- [Widgets](#widgets)
- [Schema pages](#schema-pages)
- [Database notifications](#database-notifications)
- [Saved views](#saved-views)
- [Working together](#working-together)
- [Reference](#reference)

## Introduction

A panel is a Laravel for Rust service provider. Everything it serves sits under one path, `/admin` unless `path("/backoffice")` gives another, and on one host when `domain("write.example.com")` names one: its pages, its account pages and its renderer's bundle. The panel's routes stay out of the application's `web` routes. They pass through a middleware stack of the panel's own: encrypted cookies, the session, CSRF protection, the request's locale, Inertia, and a strict Content Security Policy.

`halogen:install`, as [Installation](installation.md) runs it, writes three things. The panel goes into `src/admin/mod.rs`, its home page into `src/admin/dashboard.rs` as a [dashboard](#dashboards) with no widgets, and `src/app.rs` registers the panel with `providers.add(admin::panel())`.

A panel is named by two types: the application's user model, and the panel's ID type, as in `Panel<User, Admin>`. `Panel::new` makes the panel `halogen::Admin`, so `Panel<User>` is the panel at `/admin`. An application that serves several audiences runs a panel for each, every one named by an ID type of its own (see [Several panels](#several-panels)), and a panel may serve several tenants, each under a path or a host of its own, as `/admin/forge` or `forge.example.com/admin` (see [Tenancy](#tenancy)).

Users log in through the session guard, with the model's login field and their password, or through the [providers](#social-login) that the panel offers. `Panel::new` takes the rule that decides who may use the panel at all: a policy method that reads the user and no record, such as `AdminPolicy::view_panel`. The panel asks the rule again on each request of a logged-in user, so a user whose access is withdrawn is out at their next click. `halogen::any_user` lets every logged-in user in. It exists for development, and [`halogen:doctor`](deployment.md#checking-a-release) flags it in every other environment.

Every page of a panel is for its users, and sends a visitor who hasn't logged in to the login page. A panel whose records are partly public can open the lists and View pages of some of its resources to such visitors, under their resources' policies, with [guest access](#guest-access).

A panel serves these kinds of page, each registered by its type:

| Page | Registered with | What it is |
|---|---|---|
| A resource's list, create, edit and View pages | `resource::<PostResource>()` | A model's records, with a table and a form (see [Resources](resources.md)). |
| A record's own pages | The resource's `record_sub_navigation` | Further forms of a record, and its relation managers on pages of their own (see [A record's pages](resources.md#a-records-pages)). |
| A dashboard | `dashboard::<AdminDashboard>()` | Widgets on a grid, with filters that they read (see [Dashboards](#dashboards)). |
| A schema page | `page::<SettingsPage>()`, or `page_with` | A form that Rust lays out over data of the application's own, with a table under it if needed (see [Schema pages](#schema-pages)). |
| A custom page | `custom_page::<CalendarPage>()`, or `custom_page_with` | Content that a component of the application draws inside the panel's layout (see [Custom pages](plugins.md#custom-pages)). |
| The profile | `profile::<ProfilePage>()` | A schema page of the user's own record, at the top of the user menu (see [Authentication pages](#authentication-pages)). |
| A tenant's pages | `tenant_registration::<RegisterPublicationPage>()`, `tenant_profile::<EditPublicationProfilePage>()` | The schema pages that register a tenant and edit the current one, which the tenant menu links to (see [Registering a tenant and its profile](#registering-a-tenant-and-its-profile)). |

Resources and schema pages can also join a [cluster](#clusters), which gathers them under one item of the navigation and one path. A schema or custom page that several panels show registers in each with `page_with` or `custom_page_with`, at a slug and an item of that panel's own (see [Pages in several panels](#pages-in-several-panels)).

## The Forge's panel

The Forge, Halogen's reference application, is a software magazine. Its staff run the newsroom, the events and the audience from one panel, for each of the publisher's two titles, The Forge and The Anvil. This is that panel, reduced to three of its ten resources and without the second factor that [Multi-factor authentication](#multi-factor-authentication) adds or the Vietnamese messages that [Languages](#languages) adds:

```rust,standalone_crate
# use app::*;
use halogen::auth::social::Provider;
use halogen::form::FormDefaults;
use halogen::{
    AssetModule, Colors, DiscussionReason, HasLabel, Icon, IconAlias, MenuItem, NavigationGroup, NavigationItem, Panel,
    ResourcePage, ThemeColor,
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
use crate::models::{
    ActivityEntry, CollaborationDraft, DatabaseNotification, DiscussionMessage, PostPolicy, Publication, SavedView,
    User,
};
use crate::policies::{AdminPolicy, PortalPolicy};
use crate::write;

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
        .icons([(IconAlias::DashboardNavigationItem, Icon::Anvil)])
        .login::<StaffLogin>()
        .password_reset()
        .email_verification()
        .email_change_verification()
        .social_login([Provider::github()])
        .impersonation()
        .tenant::<Publication>()
        .tenant_registration::<pages::RegisterPublicationPage>()
        .tenant_profile::<pages::EditPublicationProfilePage>()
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
        .navigation_item(NavigationItem::resource::<resources::CategoryResource>().parent_item::<PostResource>())
        .navigation_item(
            NavigationItem::new("Analytics")
                .url("https://analytics.theforge.example")
                .open_url_in_new_tab()
                .icon(Icon::ChartLine)
                .group(Desk::Administration)
                .visible(AdminPolicy::view_analytics),
        )
        .user_menu_items([
            MenuItem::new("Style guide")
                .url("https://theforge.example/style-guide")
                .open_url_in_new_tab()
                .icon(Icon::BookOpen)
                .visible(AdminPolicy::view_style_guide),
            MenuItem::new("Contributor portal")
                .url(write::PATH)
                .icon(Icon::PenLine)
                .visible(PortalPolicy::view_portal),
        ])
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
        .discussions::<DiscussionMessage>()
        .discussion_mail([DiscussionReason::Mention])
        .broadcasting()
        .saved_views::<SavedView>()
        .collaboration_drafts::<CollaborationDraft>()
        .activity_log::<ActivityEntry>()
        .activity_log_page(AdminPolicy::view_activity)
        .activity_log_retention(1.year())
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

A panel is one chain of builder calls. What the panel builds itself, it takes by type: its ID, its tenants and their pages, the renderer, the login page, the stores of its notifications, discussions, drafts, views and log, the dashboards, the resources, the pages and the plugins, as in `.renderer::<React>()`, `.tenant::<Publication>()` and `.resource::<PostResource>()`. A link into one of its own pages is a typed URL too, such as `PostResource::url(ResourcePage::Create)`, which follows the request's panel and tenant. What may change from one deployment to the next takes a `&'static str` or an owned `String`, so that the configuration or the environment can supply it. That covers the path, the domain, the tenant domain and a home URL outside the panel, the brand name and the logos' URLs, the fonts, the theme and the asset modules, the locale and the time zone, the labels and URLs of the navigation and user menu items, and the sidebar's widths.

The rest of this page follows the panel in the order a user meets it. It starts with the panels that an application may run beside each other, the tenants that a panel may serve and bill, the renderer that draws each panel, and the account pages that open it: the login, the sign-up, the second factor, the confirmation that guards a sensitive action, an admin's acting as another user, and the guests whom a panel may let in. Then come how the panel looks, how users find their way and work from the keyboard, what they see when something fails, how forms behave, the panel's languages and clock, its requests, and how it keeps the screens of users who work on the same records in step. It ends with what the pages hold: dashboards and their widgets, schema pages, the notifications that wait for each user, the views each user keeps of the lists, and the log, discussions and drafts that the staff share. [The reference](#reference) lists every option.

## Several panels

An application may serve several audiences from panels of their own, each with its own access rule, navigation, language and pages, and the same user model. The Forge's staff work in `/admin`, and its writers, staff and freelance, pitch and draft their posts in the contributors' portal at `/write`, in Vietnamese. Filament tells its panels apart by a string ID. Halogen names each panel by a type, which implements `halogen::PanelId`:

```rust,standalone_crate
# use app::*;
use halogen::{Panel, PanelId, ResourcePage};
use halogen_react::React;

use crate::admin::pages::CalendarPage;
use crate::models::{Publication, User};
use crate::policies::PortalPolicy;
use crate::write::{DraftResource, SignUpPage};

/// The contributors' portal, beside the staff's panel at `/admin`.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

pub fn portal() -> Panel<User, Write> {
    Panel::new(PortalPolicy::view_portal)
        .id::<Write>()
        .path("/write")
        .renderer::<React>()
        .without_login()
        .registration::<SignUpPage>()
        .email_verification()
        .tenant::<Publication>()
        .locale("vi")
        .top_navigation()
        .home_url_using(|_user: &User| DraftResource::url_in::<Write>(ResourcePage::Index))
        .resource::<DraftResource>()
        .custom_page_with::<CalendarPage>(|page| {
            page.slug("meetups").navigation_label("Meetups").without_navigation_group()
        })
}
# fn main() {}
```

`Panel::new` makes the panel `halogen::Admin`, whose ID is `admin`, and `.id::<Write>()` turns it into the panel `Write`, as Filament's `id('write')` does. Call `.id` right after `Panel::new`: pages, login pages, plugins and boot callbacks are bound to the panel they are added to, so the panel fails to boot when `.id` follows one of them, naming each. `src/app.rs` registers every panel, as `providers.add(admin::panel())` and `providers.add(write::panel())`.

The ID type is what keeps two panels apart:

- **The container** holds each panel under its own type, `Panel<User, Admin>` and `Panel<User, Write>`, and a handler or a service of the application injects the one it serves, as `Inject<Panel<User, Write>>`.
- **The routes** of each panel are its own instantiations of Halogen's handlers, so a URL that a handler gives, such as the home page's, is the panel's own.
- **The URLs** name the panel by its type: `PostResource::url(page)` links into `Admin`, and `PostResource::url_in::<Write>(page)` into `Write`, as `SettingsPage::url_in::<Write>()` and `CalendarPage::url_in::<Write>()` do for a page. A URL into a panel that doesn't exist fails to compile. A run's redirect, such as a delete's back to the list, and a save's next page stay in the panel that serves the request, under its tenant when it has one.
- **The tests** reach each panel at the path it registered: `app.halogen()` the panel `Admin`, `app.halogen().panel::<Write>()` another, and `.tenant(&publication)` after either, one of its [tenants](#tenancy) (see [Tenants](testing.md#tenants)).

The application fails to boot when two panels of one user type share an ID, and when two panels share a domain and a path, whichever their user types, since their routes would answer for each other. [`halogen:doctor`](deployment.md#checking-a-release) checks every panel, under a heading for each once there is more than one, and `halogen:prune` cleans the files and logs of each.

The portal has no login page of its own: its writers log in on the magazine's login page, `/login`, the application's page that [`without_login()`](#authentication-pages) sends a guest to. Its sign-up links back there (see [Registration](#registration)). `home_url_using` sends each writer who opens the portal, or a publication's home in it, to their drafts under that publication, as `/write/forge/drafts` (see [The home page](#the-home-page)).

### Domains

`domain("write.example.com")` mounts a panel on that host, at its path: its routes answer the requests for that host alone, and its URLs, its links and its redirects name it, as laravel-rust's domain routing does. Two panels on two hosts may share a path, such as `/` on `admin.example.com` and on `write.example.com`. A host other than `APP_URL`'s and its subdomains is one of the application's [trusted hosts](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-hosts), or the application refuses its requests. A domain that isn't a host, such as one with a scheme or a path, fails the boot. A panel with tenants may also answer each of them on a host of its own (see [Tenant domains](#tenant-domains)).

### Pages in several panels

A page is a type, written once: its form, its actions, its handlers and its access check. `page_with::<P>(|page| ..)` and `custom_page_with::<P>(|page| ..)` register a schema or custom page in a panel as `page` and `custom_page` do, and say how that panel shows it, with a `PageOptions`:

- `slug("meetups")`, its path segment in this panel, under its cluster's when it joins one;
- `navigation_label`, `navigation_group` and `navigation_sort`, which place its item in this panel's navigation, and `without_navigation_group()`, which leaves the item out of the page's group, among the items that lead the navigation, in a panel that doesn't have that group;
- `navigation_badge(|user| Box::pin(async move { .. }))`, its item's badge in this panel, in place of the page's own.

Whatever the options leave out is the page's own. Each panel routes its own instantiation of the page's handlers, so `CalendarPage::url_in::<Write>()` gives its URL in the portal, its `authorize` runs in every panel that shows it, and its header actions run in each panel at that panel's path. A custom page's [handlers](plugins.md#handlers) are routed in each panel that registers the page, at `{panel}/{slug}/{handler}`: `MoveMeetup::url()` gives a handler's URL in `Admin` and `MoveMeetup::url_in::<Write>()` in the portal, each under the request's tenant, and a name that the page has no handler of answers `404`. A page that gives its component a handler's URL picks the panel with [`is_panel`](#the-panel-in-context).

The Forge's Calendar is one page: under the Newsroom in `/admin`, and in `/write` as Meetups, among the portal's few items in its top bar, where writers see the meetups they may pitch a talk for.

### Actions in several panels

An action is a type too, written once, with its input, handler, authorization, confirmation and outcomes. A resource of each panel lists it where its panel needs it, and `add_with` gives it a label, an icon, a color or a visibility of its own there. The Forge's writers send a post to review from a row of the Posts list in `/admin`, and from the primary button of a draft's edit page in `/write`, labelled in the portal's own words, through one `SubmitForReview`. A resource or a page that several panels register lists actions that show and run in one panel alone with `in_panel::<Write>(|actions| ..)`, and a run posted to a panel that doesn't list the action answers `404` (see [Several panels](actions.md#several-panels)).

### The panel in context

A definition that several panels share may differ by panel. `halogen::is_panel::<Write>()` says whether the panel `Write` serves the request, or served the request that queued the current work, so an action's handler, a page's `mount`, `title` or `props`, or a resource's `query` decides by a type rather than a string:

```rust,standalone_crate
# use app::*;
use halogen::{PanelId, is_panel};

use crate::models::Post;

/// The contributors' portal.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// The heading of a post's review: the contributor's in the portal, the editor's in `/admin`.
pub fn review_heading(post: &Post) -> String {
    match is_panel::<Write>() {
        true => format!("Your pitch: {}", post.title),
        false => format!("Review: {}", post.title),
    }
}
# fn main() {}
```

A widget reads it from its context as `context.is_panel::<Write>()`. Outside a panel's request, and outside the work that one queued, no panel is current, and `is_panel` answers `false`.

### Generating a panel

`laravel make:halogen-panel Write` writes `src/write/mod.rs`, with the ID type `Write` and a panel at `/write` that names it. It declares the module among the crate's other plain modules, before any module under an attribute such as `#[cfg(doctest)] mod docs;`, and registers the panel in `src/app.rs` after the application's other providers, as `halogen:install` registers the first. The panel starts with the renderer of the first, a home dashboard and no resources. `laravel make:halogen-page Guidelines --panel Write` then writes a page into `src/write/pages/` and adds it to that panel (see [Generating a page](#generating-a-page)).

## Tenancy

One panel may serve several tenants, as Filament's tenancy does: the titles of a publisher, each with its own posts, writers and readers, or the teams of a product. Each user belongs to some of the tenants and switches between them in the tenant menu at the top of the sidebar, and the panel's pages show the tenant whose path or host the URL names.

`tenant::<Publication>()` names the tenants' model. The model implements `halogen::Tenant`, which names a tenant in the menu, and the user model implements `HasTenants<Publication>`, which says which tenants a user belongs to:

```rust,standalone_crate
# use app::*;
use halogen::{HasTenants, Panel, Tenant};
use halogen_react::React;
use laravel::model::{BelongsToMany, model};

use crate::models::User;
use crate::policies::AdminPolicy;

/// A title of the publisher, whose staff belong to it through the `publication_user` table.
#[model]
pub struct Publication {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub logo: Option<String>,

    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

halogen::columns!(Publication);

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn avatar_url(&self) -> Option<String> {
        self.logo.clone()
    }
}

impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Publication::query()
            .has_where(Publication::users, User::id.eq(self.id))
            .order_by(Publication::name.asc())
            .get()
            .await
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Publication::query()
            .has_where(Publication::users, User::id.eq(self.id))
            .filter(Publication::id.eq(publication.id))
            .exists()
            .await
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Publication>()
        .tenant_slug_attribute(Publication::slug)
}
# fn main() {}
```

- **`Tenant`** is Filament's `HasName`, `HasAvatar` and `HasCurrentTenantLabel` in one trait: `name`, which the menu shows; `avatar_url`, an image such as the tenant's logo, or none for its initials; and `current_tenant_label`, a line above the current tenant's name, such as "Current publication", or none. The model needs a `halogen::columns!` line, through which the panel reads its key.
- **`HasTenants<T>`** answers for a user: `tenants`, those they belong to, in the order the menu lists them; `can_access_tenant`, whether they may open the panel under a tenant; and `default_tenant`, where the panel's own path and the login lead them, the first of `tenants` unless the user model says otherwise, as Filament's `HasDefaultTenant`.

Each resource of the panel then says whose its records are: a tenant's, through a column, a parent record or a join table, or every tenant's alike (see [Tenants](resources.md#tenants)). The panel fails to boot while one of its resources says neither.

### Under a tenant

The panel's pages answer under `{panel}/{tenant}`, as `/admin/forge/posts`: its dashboards, resources, schema and custom pages, clusters, uploads and global search, the user's profile, and the Activity page. The tenant's segment is its route key, as laravel-rust's route model binding finds a model. `tenant_slug_attribute(Publication::slug)` finds tenants by another column, as Filament's `slugAttribute`, through the route `{panel}/{tenant:slug}`, and `tenant_route_prefix("publication")` puts every tenant under one more segment, `/admin/publication/forge`, so that a tenant's slug never meets one of the panel's own paths. With a [tenant domain](#tenant-domains), the same pages answer on the tenant's own host instead.

Each request under a tenant goes through these steps once the user is logged in and has passed the panel's gates, their verified address and their second factor among them:

- **`IdentifyTenant` finds the tenant.** A tenant that doesn't exist, and one that `can_access_tenant` denies the user, answer `404`, as Filament's `IdentifyTenant` does, so a URL never tells a user which tenants they don't belong to.
- **The request's code reads it.** `halogen::tenancy::key::<Publication>()?` gives its key in a resource's hooks, an action's handler, a page's `mount` or a listener, from the request's hidden context. It fails where no tenant was identified, such as in a console command. A handler of the application reads the tenant itself with `request.extension::<Publication>()`.
- **`tenant_middleware(..)` runs**, the application's middleware for the routes under a tenant, after the panel found the tenant, as Filament's `tenantMiddleware`.
- **The subscription is checked**, in a panel that [requires one](#billing), before the page or the write.
- **The links stay in the tenant.** Every URL that the panel builds follows the request's tenant: the navigation, the breadcrumbs, the logo's link home, a run's redirect, a relationship field's option form, `PostResource::url(page)`, a page's `url()` and a handler's. `halogen::tenancy::url(&publication)?` gives the home of any tenant in the request's panel.

Each resource reads the records of the request's tenant as its own declaration says, a column-owned resource checks its `unique()` values within the tenant, each saved view belongs to the tenant it was saved under, and the test kit's [`assert_tenant_isolation`](testing.md#tenants) checks that no request of the panel reaches another tenant's record. What the browser keeps for each user is kept for each tenant as well: a list's last query and the columns' layout, so that a user who switches to another tenant never meets the first one's last search.

### Where a member lands

The panel's own path, `GET {panel}`, leads to the user's default tenant, as the login does through it:

- **A member** goes to their default tenant's home, `{panel}/{tenant}`, which shows the panel's [home page](#the-home-page) under that tenant: its home dashboard, or the URL that `home_url_using` gives the user there, such as the portal's drafts at `/write/forge/drafts`.
- **A user who belongs to no tenant** goes to the [page that registers one](#registering-a-tenant-and-its-profile), when the panel has it and its policy lets them in. Otherwise they wait for someone to add them to one: the panel answers `403` with its error page, whose message, `tenancy.waiting` in the panel's [catalog](#languages), says that they belong to no tenant yet and will find it here once they do. The Forge's freelance writers sign up for the portal and wait there until an editor adds them to a publication.

What belongs to the user rather than to a tenant stays under the panel's own path: the login pages, the sign-up, the email verification prompt, the second factor's challenge and set-up, the confirmation of a password, an email change's links, impersonation, the authorization of the user's own broadcast channel, and the application's `routes` and `authenticated_routes`. The tenant's broadcast channels are authorized under the tenant (see [Broadcasting](#broadcasting)).

### Work outside a request

Halogen's own queued work carries the panel and the tenant of the request that queued it, and enters them as it starts: a queued action's chunks and its summary, a queued export's jobs and its file, an import's workflow, and a discussion's notifications, which reach each reader under the tenant that the message was posted under. A tenant-owned resource's queries in that work keep to the tenant, and the URLs that it builds, such as an export's download, lead under it. laravel-rust's queue hands an application's own job the hidden context of the request that dispatched it, so `halogen::tenancy::key` and `is_panel` read the same there as in the request.

Code that runs outside any request reaches no tenant-owned record, since no tenant was identified: a console command, a scheduled task, or a test that calls a resource's methods itself. A test runs such code under a tenant with `app.halogen().tenant(&forge).scope(async || ..)`, as its requests run (see [Tenants](testing.md#tenants)).

A panel with tenants has no [guest access](#guest-access), since a guest belongs to no tenant: the boot fails with both, as it does when a tenant's setting comes without `tenant::<T>()`, or when the slug attribute is a column of another model than the tenants'.

### Tenant domains

`tenant_domain("{tenant}.example.com")` answers each tenant on a host of its own, as Filament's `tenantDomain`: The Forge's posts would be at `forge.example.com/admin/posts` rather than `/admin/forge/posts`. The routes under a tenant form a domain group of laravel-rust's routing, at the panel's path, and everything [Under a tenant](#under-a-tenant) says holds on the tenant's host:

- **The host names the tenant.** Its `{tenant}` label is the tenant's route key. laravel-rust's domain parameters capture one label of the host and name no binding field, so the tenant model sets its route key, as `#[model(route_key = "slug")]` does, in place of the panel's `tenant_slug_attribute`. A tenant whose route key isn't one label of a host, of letters, digits, `-` and `_`, has no host, and the tenant menu leaves it out.
- **It fails closed.** A host whose tenant doesn't exist, or that the user doesn't belong to, answers `404`, as a tenant's path does. A tenant's pages answer on its host alone, so `/admin/forge/posts` and `/admin/posts` on any other host answer `404` too.
- **The panel's own pages stay on the panel's host**: the login pages, the page that registers a tenant and the user's account, on the panel's [domain](#domains) when it has one, and on `APP_URL`'s host otherwise. Every link to them from a tenant's host leads there, and the panel's own path leads to the default tenant's host.
- **The session reaches every host** once `SESSION_DOMAIN` names their parent domain, as `.example.com`, so that the login on the panel's host holds on the tenants' hosts. In production, the tenants' hosts are among the application's [trusted hosts](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-hosts), as `trust_hosts(["example.com", "*.example.com"])`.
- **The URLs name the host.** `halogen::tenancy::url(&publication)?`, the tenant menu's other tenants and every URL that the panel builds under a tenant lead to the tenant's host, with the scheme and the port of the panel's own URL. The tenant menu leads to another host with a full page load, and the panel's own path sends an Inertia visit, such as the login's, to the default tenant's host through `inertia::location`, since a visit's request can't cross origins. The renderer's `panel.path` stays the panel's path, which the tenant's host serves.

The boot fails when the tenant domain isn't a host with one `{tenant}` label, such as one with a scheme, a port, a path or another parameter, when it comes with `tenant_slug_attribute` or `tenant_route_prefix`, which shape a path that the host has no use for, and without `tenant::<T>()`. A test reaches a tenant's host with `app.halogen().tenant(&forge)`, as it reaches a tenant's path.

### The tenant menu

The tenant menu heads the sidebar, after shadcn's team switcher, or the bar above the page when the navigation is there. It shows the current tenant's avatar, or its initials, its label and its name, and opens on:

- **the user's other tenants**, each leading to the page that the user is on, under that tenant: a list to its list, a page to its page, and a record's page, which the other tenant doesn't have, to its resource's list. The list loads as the menu opens, as the optional shared prop `tenants`, so no visit reads the user's memberships. From ten tenants on, a search field narrows them, as Filament's does;
- **the items of `tenant_menu_items([..])`**: links, and typed [user menu actions](actions.md#user-menu-actions), as the user menu takes them, which run under the tenant at `{panel}/{tenant}/tenant-menu/actions/{name}`;
- **the tenant's billing**, "Billing" in the panel's language, in a panel with a [billing provider](#billing);
- **the tenant's profile** and **the page that registers a tenant**, each for the users whom its policy lets in.

`without_tenant_switcher()` keeps the menu without the list of tenants, as Filament's `tenantSwitcher(false)`, and `without_tenant_menu()` leaves the menu out. The `TenantMenuBefore` and `TenantMenuAfter` [render hooks](plugins.md#render-hooks) surround it. The menu's code loads in a chunk of its own, in a panel with tenants alone.

Every page shares the current tenant as `panel.tenant`, with its `name`, its `avatarUrl`, its `label`, its `url`, which is its home, and its `menu`. A page under a tenant gives the renderer the tenant's path as `panel.path`, as `/admin/forge`, which its resources, uploads and menus are under, or the panel's own path on a tenant's host.

### Registering a tenant and its profile

`tenant_registration::<RegisterPublicationPage>()` adds the [schema page](#schema-pages) that registers a tenant, at its slug under the panel's own path, as `{panel}/new`, outside any tenant. `tenant_profile::<EditPublicationProfilePage>()` adds the schema page that edits the current tenant, at its slug under the tenant, as `{panel}/{tenant}/publication`, beside the user's own profile at `{panel}/{tenant}/profile`. Each is a schema page with its own policy, which decides who may register a tenant and who may edit one, as Filament's `tenantRegistration` and `tenantProfile` pages. Neither has an item in the sidebar: the tenant menu links to them. The page that registers a tenant shows no navigation, which belongs to a tenant. Two pages of one slug fail the boot, so the tenant's profile takes a slug other than the user's.

`laravel make:halogen-page RegisterPublication --tenant-registration` writes the first, for the model that `--model` names or that the page's name holds, at the slug `new`. Its form takes the tenant's name and slug, and its `submit`:

1. refuses a slug that `halogen::tenancy::is_reserved_slug` names, one of the panel's own paths such as `new` or `logout`, which would shadow the tenant's;
2. checks that no other tenant has the slug;
3. creates the tenant and attaches the user as its first member;
4. leads to the registered tenant's home, `halogen::tenancy::url(&tenant)?`.

`laravel make:halogen-page EditPublicationProfile --tenant-profile` writes the second, at the tenant model's name in kebab case, here `publication`. Its `mount` reads the tenant with `halogen::tenancy::key`, and its `submit` updates it. Both pages take the tenant model's policy, `create` for the one and `update` for the other, and add their columns to the form, its data and the write. The Forge's admins launch a title from the publication menu and edit the current title's name, tagline, logo and color on its profile.

### Billing

A product that sells its tenants a plan bills them, as Filament's billing providers do: each tenant has a billing page, and the panel may require a subscription before the tenant's pages. Halogen bundles no payment client. The application implements `halogen::BillingProvider<T>` over whatever records its subscriptions, usually a table that its payment service's webhooks keep, and the panel does the rest the same way for every provider:

```rust,standalone_crate
# use app::*;
use halogen::{BillingProvider, HasTenants, Panel, Tenant};
use halogen_react::React;
use laravel::http::{Redirect, Request, Response};
use laravel::model::model;
use laravel::prelude::IntoResponse;
use laravel::time::Timestamp;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A customer of the product, found by its slug in its URLs.
#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

halogen::columns!(Team);

impl Tenant for Team {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Team> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Team>> {
        Team::query().order_by(Team::name.asc()).get().await
    }

    async fn can_access_tenant(&self, _team: &Team) -> laravel::Result<bool> {
        Ok(true)
    }
}

/// A team's paid period, which the payment service's webhook writes.
#[model]
pub struct Subscription {
    pub id: i64,
    pub team_id: i64,
    pub ends_at: Timestamp,
}

/// The product's billing: its own subscriptions, and the payment service's portal.
pub struct Subscriptions;

impl BillingProvider<Team> for Subscriptions {
    async fn billing(&self, team: &Team, _request: &Request) -> laravel::Result<Response> {
        Ok(Redirect::to(format!("https://billing.example.com/portal/{}", team.slug)).into_response())
    }

    async fn is_subscribed(&self, team: &Team) -> laravel::Result<bool> {
        Subscription::query()
            .filter(Subscription::team_id.eq(team.id))
            .filter(Subscription::ends_at.gt(Timestamp::now()))
            .exists()
            .await
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Team>()
        .tenant_billing_provider(Subscriptions)
        .requires_tenant_subscription()
}
# fn main() {}
```

`tenant_billing_provider(Subscriptions)` adds the tenant's billing page at `{panel}/{tenant}/billing`, or at another slug that `tenant_billing_route_slug("plan")` sets, and the Billing item of the [tenant menu](#the-tenant-menu). The page answers whatever the provider's `billing` returns for the tenant: a redirect to the payment service's portal, or a page of the application's own. An Inertia visit that the provider redirects follows with a full page load, through `inertia::location`, since a portal is no page of the panel.

`requires_tenant_subscription()` asks the provider's `is_subscribed` before every page and write under a tenant, as Filament's `requiresTenantSubscription` does. Filament has its provider return a middleware of the application's own; Halogen owns the middleware, `RequireTenantSubscription`, and asks the provider a typed question, so the redirect, the routes that stay open and the handling of Inertia are the same for every provider. A tenant that isn't subscribed:

- gets a `303` to its billing page from a visit or a form's write, with a warning toast that its subscription isn't active, in the words of the panel's `tenancy.billing.unsubscribed` message;
- gets a `402` from a request that expects JSON, such as a field's options;
- never reaches the page's or the write's handler, so a write writes nothing.

The billing page, the logout, the user's account and profile, the tenant's profile and the tenant menu's actions stay open, so a tenant can always reach its billing and its users their own account. A resource or a page says otherwise for itself: `#[halogen::resource(.., requires_tenant_subscription = false)]` and `#[halogen::page(.., requires_tenant_subscription = false)]` keep it open under a panel that requires a subscription, as a product's help pages stay open, and `= true` requires one under a panel that doesn't. A custom page sets `const REQUIRES_TENANT_SUBSCRIPTION: Option<bool>`, a [record page](resources.md#record-pages) needs what its resource needs, and a store-backed resource says it the same way.

The boot fails when a billing provider comes without `tenant::<T>()`, when it bills another model than the panel's tenants, when the billing page's slug is a resource's or a page's, and when the panel, a resource or a page requires a subscription without a provider, which nothing could confirm. The Forge's publisher doesn't bill its own titles, so The Forge has no billing; Halogen's own tests hold the hooks to a provider fixture.

## The renderer

Halogen describes a panel in Rust as a schema, and a [renderer](renderers.md) draws that schema in the browser. `renderer::<React>()` chooses `halogen-react`, Halogen's renderer, which draws with React. The renderer's crate embeds its built bundle in the application's binary: the script, the stylesheet, the fonts, and a chunk for each page. The panel serves the bundle under `/vendor/halogen-react/`, each file at its content hash, so the panel runs with no frontend build and no Node. Panels with the same renderer share its bundle and its route.

Whatever this page says the browser shows is what `halogen-react` draws. The application's own frontend code is written for the renderer too. The [custom theme](#custom-theme) imports its stylesheet, an [asset module](plugins.md#asset-modules) names it, as `AssetModule::new::<React>(..)` does, and the generators write its components. Components written as [custom elements](plugins.md#custom-elements), which the generators write with `--element`, run under any renderer.

A panel without a renderer fails to boot. So does a panel whose renderer was built for another schema version than its `halogen`, and the boot report says which ([the boot check](testing.md#the-boot-check)).

## Authentication pages

A guest arrives at the login page, `{panel}/login`. Its form asks for the login, the password, and whether to remember the user. The focus starts in the login, both inputs carry the `autocomplete` tokens that password managers fill in, and a button beside the password reveals what was typed. The login is checked as its field writes it, trimmed like any typed text (see [Form defaults](#form-defaults)), so an address pasted with a space at either end still logs its user in. A user whom the panel's access rule refuses gets the same answer as a wrong password, so the page never tells who has an account.

Every failed attempt counts against two limits. A login may fail five times a minute from one IP address. The address also has its own limit across all the logins it tries (see [Security](security.md#panel-access)), five a minute unless `login_rate_limit(Limit::per_minute(10))` sets another. Past either limit, the form keeps what the user typed, and an error under the login takes the focus and says how many seconds to wait, as "Too many attempts. Try again in 42 seconds.". A successful login clears its own count.

The other account pages and flows take one call each:

- `without_login()` drops the panel's login page and sends guests to the application's own, the handler marked `#[laravel::auth::page(login)]`, which returns them to the page they asked for once they log in. The panel's own path then stands for its login: a link to it, such as the sign-up's, leads a guest there, and an Inertia visit loads it in full, since the application's login page is no page of the panel. The Forge's contributors' portal logs its writers in on the magazine's `/login`.
- `password_reset()` puts a "Forgot password?" link under the login form. At `{panel}/forgot-password`, the user asks for a link, and the reply reads the same for every address, whether or not it has an account. laravel-rust's `ResetPasswordEmail` sends the link, to `{panel}/reset-password/{token}`, through the queue, so a worker must run. An email that can't be queued goes to Laravel for Rust's error reporting, and the user sees the same reply. A link works once, for 60 minutes, and setting the password logs the user out of their other sessions. Each of the two pages accepts two requests a minute from one IP address, and the page that sets the password also two for one login. Beyond that, each keeps its form and names the wait, as the login does. "Back to login", under the request form, is a plain link.
- `registration::<Register>()` lets guests sign up at `{panel}/register`, from a "Sign up" link under the login form (see [Registration](#registration)).
- `email_verification()` holds a user whose email address isn't verified at `{panel}/verify-email` until they verify it, with a button that sends another link. The user model derives `MustVerifyEmail`. The link opens the application's page marked `#[laravel::auth::page(verify_email)]`, which sends the user back to the panel.
- `email_change_verification()` changes a user's address only once its owner opens a link mailed to it (see [Email change verification](#email-change-verification)).
- `social_login([Provider::github()])` adds a button for each provider to the login page (see [Social login](#social-login)).
- `profile::<ProfilePage>()` gives each user a [schema page](#schema-pages) of their own record, at the top of the user menu, at `{panel}/profile`, or `{panel}/{tenant}/profile` under the current tenant in a panel with [tenants](#tenancy). Under its form, a user changes their password by typing the current one, which logs them out of their other sessions. With `email_verification()`, saving an address that isn't verified sends it a link at once. `laravel make:halogen-page Profile --profile` writes the page.

Behind the login, `multi_factor_authentication(..)` asks for a [second factor](#multi-factor-authentication), `password_confirmation(..)` sets how long a user's [confirmation that it's them](#password-confirmation) lasts before a sensitive action asks again, `impersonation()` lets admins [act as another user](#impersonation), and `guest_access()` lets visitors who haven't logged in [read what their policies allow](#guest-access). Every one of these flows throttles its requests and dispatches its own [security events](security.md#security-events), which the panel's [activity log](activity-log.md) records. The account pages answer under the panel's own path, outside any tenant.

### Login pages of your own

`login::<StaffLogin>()` makes a type of the application the login page. It can put words above the form, arrange the fields another way, or check something before the password. The type implements `halogen::auth::Login`, whose `form` lays out the page's form from the panel's own fields: the login, the password and "Remember me". The Forge's login page tells whoever arrives that the panel is for the magazine's staff, and reminds newcomers where their password comes from:

```rust,standalone_crate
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

The form is a Halogen form of one column, with every field and layout that a resource's form has. `LoginFields` holds the three panel fields as `login`, `password` and `remember`. Each is a field builder that takes further modifiers, such as `helper_text`, so a page may also place them one at a time. A form without them logs nobody in. The login that the form validates is the one checked against the password and counted by the throttle. A modifier that changes what its field writes, such as a `dehydrate_state` that lowercases the address, therefore changes which login logs in.

`type Data` is whatever the form collects beyond the panel's fields: `()`, or a struct that derives `halogen::Input`, whose keys the page's own fields write, such as a captcha's token. The form validates them by their fields' rules. `authenticate(data, request)` then checks the request, before the password is checked. An error refuses the login and counts as a failed attempt, and an `InvalidInput` on a field shows beside that field. The password is still unchecked at that point, so the refusal reveals nothing about the account.

`password_reset_pages::<RequestReset, NewPassword>()` makes the password reset pages the application's own in the same way:

- The first type implements `RequestPasswordReset`, whose `form` lays out `RequestPasswordResetFields`, the login. The page looks the login up as its field writes it, and answers every request that its `authenticate` allows in the same words.
- The second implements `ResetPassword`, whose `form` lays out `ResetPasswordFields`: the link's login, read-only, then the new password and its confirmation. The page takes the login exactly as the link carries it, since the token was issued for that login.

Each has its own `Data` and `authenticate`. `password_reset()` is this call with the panel's own two pages.

### Registration

`registration::<Register>()` lets guests open an account at `{panel}/register`, as Filament's `registration()` does. The page is a type of the application that implements `halogen::auth::Registration`:

- `form` lays the sign-up out from `RegistrationFields`: the name, the login, the password and its confirmation, in that order unless the page arranges them otherwise, beside fields of its own;
- `type Data` is what those own fields collect, `()` or a struct that derives `halogen::Input`, such as the acceptance of the terms;
- `register(account, request)` creates the user from the validated `NewAccount`, with its `name`, its `login` as the field writes it, its `password`, which the form checked against its confirmation and the password rules, and the page's `data`.

A guest's form has no table to check a `unique` rule against, so `register` checks itself that the login is free, and an `InvalidInput` on a field shows beside that field while the form keeps what the guest typed. The sign-up logs the new user in. With `email_verification()`, it also sends them a link and holds them on the prompt, so that they open the panel only once their address is verified, and the panel's access rule still decides what they may open. Two sign-ups a minute from one IP address, and two for one login, are allowed; beyond that the form names the wait, as the login does. Each sign-up dispatches `Registered`.

The page links to the login for a user who already has an account: the panel's login page, or with `without_login()` the panel's own path, where the application's login page takes them and returns them to the panel once they log in. The application's login page links to the sign-up when it wants to, as a link to `{panel}/register`.

`laravel make:halogen-page Register --registration` writes the page. The Forge's staff never sign themselves up: an admin creates each account, and the newcomer sets their password from the reset link of their invitation. Its freelance writers sign up in the contributors' portal, at `/write/register`, from a link on the magazine's login page: the sign-up creates a contributor who belongs to no publication, and once they verify their address they [wait](#where-a-member-lands) until an editor adds them to one. [Account flows](testing.md#account-flows) shows how a test signs a guest up.

### Email change verification

`email_change_verification()` changes a user's email address only once the new address proves to be theirs, as Filament's `emailChangeVerification()` does. The profile's `submit` calls `halogen::auth::request_email_change(user, &profile.email)` in place of writing the address:

- the new address receives a link that makes it the user's address, verified, which works once, for 60 minutes, while the user's address is still the one it replaces;
- the old address receives a notice with a link that puts it back, which works for a day, even without a login, as after a stolen session;
- a toast tells the user where the link went, and their address stays as it is until the link is opened.

Nothing waits in the database: the signed links carry the change, into the panel whose profile asked for it. A user asks for two changes a minute at most. The user model implements `HasEmailChangeVerification`, whose `change_email` writes the verified address, which a unique index refuses when another user took it meanwhile, and whose `find_for_email_change` reads the user again for the notice's link. It also converts into a mail `Address`. The request, the change and its reversal dispatch `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. The Forge's staff change their address on their profile this way, since the address signs them in and receives their password resets.

### Social login

`social_login([Provider::github()])` puts a button for each provider on the login page, as Filament's social login plugin does, on laravel-rust's `laravel::auth::social`. `Provider::github()` and `Provider::google()` name the common providers, `Provider::new("gitlab")` any other that laravel-rust knows, and `label(..)` and `scopes([..])` word the button and widen what the provider is asked for. A provider's button shows once its client ID and secret are configured, as `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET`, and leads to `{panel}/auth/{provider}/redirect`. The provider sends the user back to `{panel}/auth/{provider}/callback`, the URL that its `*_REDIRECT_URI` names.

The user model implements `HasSocialLogin`, whose `find_for_social_login(profile)` links the provider's profile to a user of the application, or refuses with `None`. The panel's access rule then checks that user, and a user with a second factor meets the [challenge](#multi-factor-authentication) before they are in, as after a password. A cancelled login, a profile that links to no user and a user whom the panel refuses go back to the login page with a toast, and each counts against the provider's account and the IP address as a failed password does, five a minute. The panel fails to boot without providers, with two of one name, and without its login page.

The Forge's staff sign in with GitHub, which links a staff member whose GitHub account verified their staff address, and never creates an account. The public deployment has no OAuth app, so it shows no button.

### Multi-factor authentication

`multi_factor_authentication(..)` asks for a second factor after the password, from the providers that each user turns on. The Forge offers its staff three, and requires one of editors and admins:

```rust,standalone_crate
# use app::*;
use halogen::Panel;
use halogen::auth::{AppAuthentication, EmailAuthentication, MultiFactorAuthentication, PasskeyAuthentication};

use crate::admin::profile::ProfilePage;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .profile::<ProfilePage>()
        .multi_factor_authentication(
            MultiFactorAuthentication::new()
                .app(AppAuthentication::new().recoverable())
                .email(EmailAuthentication::new())
                .passkeys(PasskeyAuthentication::new())
                .required_for(AdminPolicy::requires_multi_factor_authentication),
        )
}
# fn main() {}
```

Each provider needs columns on the user model, which a derive reads and writes with typed queries, so a user type without them fails `cargo check`. The secrets and the recovery codes are `#[serde(skip)]`, so that no page ever sends them:

| Provider | Derive | Columns |
|---|---|---|
| `AppAuthentication`: codes from an authenticator app | `HasAppAuthentication` | `app_authentication_secret: Option<Encrypted<String>>`, `app_authentication_last_step: Option<i64>` |
| `.recoverable()`: recovery codes for a lost device | `HasAppAuthenticationRecovery` | `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>` |
| `EmailAuthentication`: a code by email | `HasEmailAuthentication` | `has_email_authentication: bool` |
| `PasskeyAuthentication`: a passkey | `HasPasskeys` | `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>` |

- **App codes** are the six digits of SHA-1 every 30 seconds that every authenticator app reads from an `otpauth://` URL, checked one period either side of now. A code passes once: the step that passed goes into the user's row through a conditional update, so the same code fails afterwards, on any server. The secret is encrypted with `APP_KEY`. `recoverable()` gives the user 8 recovery codes as they set the app up, each of which passes once in place of a code; `recovery_code_count(n)` gives another number, `without_recovery_code_regeneration()` keeps users from replacing theirs, and `brand_name(..)` names the account's issuer in the app rather than the panel's brand.
- **Email codes** are six digits from the system's secure random source, mailed through the queue as the challenge opens, valid for 4 minutes unless `code_expiry_minutes(n)` says otherwise. The cache holds the code's hash for that browser's session alone, a later code replaces an earlier one, a user may ask for two a minute, and a code passes once.
- **Passkeys** sign in with the device's fingerprint, face or PIN, on WebAuthn. Their relying party is `APP_URL`'s host, so they work only there and over HTTPS (see [Deployment](deployment.md#the-environment)). A passkey's signature counter must grow, which refuses a cloned authenticator. They come with the `passkeys` [cargo feature](installation.md#cargo-features), on by default.
- **A provider of your own** implements `MultiFactorAuthenticationProvider` and joins with `provider(..)`.

A user with a provider on isn't logged in by the password: it leads to `{panel}/multi-factor-authentication/challenge`, which logs them in once a provider accepts its answer. The challenge lasts 10 minutes and allows 5 attempts a minute per user, and its code inputs are [`OneTimeCodeInput`](fields.md)s, one box per digit, which a pasted or autofilled code fills at once. Every logged-in route asks for the challenge too, of a session that logged in anywhere else in the application. `required()` or `required_for(ability)` makes the users it covers turn a provider on: until they do, every page leads them to `{panel}/multi-factor-authentication/set-up`.

Users turn their providers on and off, see how many recovery codes they have left, replace them, and add and remove passkeys on their [profile](#authentication-pages), which the panel fails to boot without. The Forge's Staff resource has a "Reset multi-factor authentication" action for an admin, which turns every factor of a colleague off when they lost their phone and their recovery codes. The [test kit](testing.md#multi-factor-authentication) computes a user's current app code, so a feature test logs in through the challenge.

### Password confirmation

Some actions are worth asking again for, even of a logged-in user, such as changing a colleague's role or inviting a member of staff. An action marked [`requires_password_confirmation()`](actions.md#triggers) runs only for a user who confirmed it's them within the panel's timeout, three hours unless `password_confirmation(15.minutes())` sets another, as Laravel's `auth.password_timeout`. A span that isn't positive, or that counts months or years, whose length varies, panics as the panel is built.

A run without a recent confirmation leads to the confirm page, `{panel}/confirm-password`, under the panel's own path even from a page under a tenant, and once it passes, back to the page that the run came from, where the user runs the action again. A request that expects JSON gets `423` instead. The page asks for the user's password, or, for a user with a second factor on, for a code or a passkey of that factor, and the session keeps when the user answered, for that user alone: an admin [acting as another user](#impersonation) brings no confirmation of their own along. It allows 5 wrong answers a minute for a user from one IP address, as well as the panel's `login_rate_limit` for the address, and dispatches `PasswordConfirmed` or `PasswordConfirmationFailed`. The page is a simple page, as wide as the login, and nothing but the session's own entry is stored.

The Forge asks an admin to confirm before they change a colleague's role from the Staff list, and an editor before they invite staff from the Settings page.

### Impersonation

`impersonation()` lets the users whom the user model allows act as another user, as Filament's impersonation plugins do: the panel then shows exactly what that user sees, until the impersonator stops. The user model implements `HasImpersonation`:

- `can_impersonate()` names who may act as others, nobody unless the application says otherwise;
- `can_be_impersonated()` names who others may act as, everyone who may not impersonate others unless the application says otherwise, so an admin is never impersonated by default;
- `find_for_impersonation(id)` reads a user again from the database, as the impersonation starts and as it stops.

`ImpersonateAction` starts it, from the rows or the View page of a resource whose model is the panel's user. It shows to a user whom `can_impersonate` allows, on a record that `can_be_impersonated` allows and that the panel's access rule lets in, never on the user's own record. Its run leads the browser to a signed link of the panel that ran it, which works for a minute, for the user who ran it, where the switch happens: the session keeps the impersonator's key alone, and the guard logs the other user in, with their second factor counted as passed, since the impersonator passed their own to get there. Every page then shows a banner with "Stop impersonating", which logs the impersonator back in and forgets the key, at `DELETE {panel}/impersonation`. Starting and stopping dispatch `ImpersonationStarted` and `ImpersonationStopped`, which name both users, so the [activity log](activity-log.md) says who acted as whom. In a panel with [tenants](#tenancy), both lead to the home of the default tenant of the user who is then logged in.

A resource that lists `ImpersonateAction` in a panel without `impersonation()` fails the boot, which names the resource and says to add `impersonation()`, rather than an action that would fail at its first run. The Forge's admins act as a writer from the Staff list's rows, to see the draft or the button that the writer can't find.

### Guest access

`guest_access()` lets guests, visitors who haven't logged in, open the lists and the View pages of the resources whose policies let a guest in, as Laravel's policies let guests in through a `?User` parameter. A policy method that takes `&User` denies a guest without running, and one that takes `Option<&User>` runs for a guest with `None`, as laravel-rust's `Ability` does. A resource's policy lets guests list its records with such a `view_any`, and view them with such a `view`, with `view = true` on the resource:

```rust,standalone_crate
# use app::*;
use crate::models::{Post, User};

/// What the readers of a public panel may read of the posts: every published post, signed in or not,
/// while only staff change them.
pub struct ReadingPolicy;

impl ReadingPolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
        true
    }

    pub fn view(_user: Option<&User>, post: &Post) -> bool {
        post.published
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _post: &Post) -> bool {
        false
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        false
    }
}
# fn main() {}
```

What a guest sees follows the same rule all the way down:

- **Records.** A resource's `query`, and its `#[filter]`, `#[search]`, `#[tab]` and `#[ternary]` methods, run for a guest when they take `Option<&User>`, and reach no record for a guest when they take `&User`, so a scope that needs a user never widens for a guest. A store-backed resource reads its store for a user, so it shows a guest nothing.
- **What shows of them.** A column's `visible_when` and an entry's `visible_to` show to a guest only through a method that takes `Option<&User>`. A guest's table is read-only: its rows offer no action and no selection, its header no action, and the list has no saved views, no widgets, and no relationship filter, whose options would be records of another resource.
- **The View page** shows the resource's infolist as a guest may see it on the record, with its lazy sections, and no action, relation manager, widget, activity or discussion. A resource without an infolist shows a guest none of its records, since its form's fields decide what a user sees through abilities of their own.
- **The sidebar** lists the resources that a guest may list, outside clusters, and the links whose `visible` allows a guest. A link whose `url_using` builds its URL for a user, a page, a cluster and the panel's own pages don't show, and neither does a [navigation of each user](#the-navigation-of-each-user), which needs a user: a guest sees the panel's own navigation. A guest has no user menu and no bell, and their command palette lists pages and no records.

Every other page, the dashboard and the create and edit pages among them, sends a guest to the login page, as does a list or a record that the policy refuses them, which returns them there once they log in. A request that expects JSON gets the refusal itself. A logged-in user goes through the panel's access rule and its gates as on any panel, and the panel's `auth_middleware` runs for guests on the lists and View pages too. A panel with [tenants](#tenancy) answers its pages under a tenant that a guest doesn't belong to, so it has no guest access, and the boot fails with both. The Forge's panels are for its staff and its writers, so they open nothing to guests; the [test kit](testing.md#guest-access) sends a request as a guest by leaving out `acting_as`.

### Paths and passwords

`login_route_slug("sign-in")` moves the login page to `{panel}/sign-in`. `registration_route_slug` moves the sign-up page, and `request_password_reset_route_slug` and `reset_password_route_slug` move the two password reset pages, whose emailed link then opens `{panel}/{slug}/{token}`. A slug is a single path segment of letters, digits, `-` and `_`. Any other slug fails the boot. So does a resource, page or cluster whose slug is one of these, since the account pages would hide its routes.

`without_revealable_passwords()` takes the reveal button off the panel's own password inputs: the login's, the sign-up's, the reset's new password, the confirm page's and the profile's password change. In the application's forms, a `TextInput` has that button only with its own `revealable()`.

## Branding and theme

The panel's name heads the sidebar and ends every browser tab's title, as in "Posts · The Forge". It is the application's name, `APP_NAME`, which the panel reads from the configuration as it registers, unless `brand_name` gives another. The Forge sets it in its `.env`. Without a logo, the panel shows its name beside a monogram of its initials, in the sidebar and on the login page. In the sidebar, the name or the logo links to the panel's [home page](#the-home-page), under the current tenant in a panel with [tenants](#tenancy).

- `brand_logo("/logo.svg")` shows a logo in place of the name, in the sidebar and on the login page, with the name as the logo's text alternative. `dark_mode_brand_logo` gives dark mode a logo of its own, and `brand_logo_height` sets the height of both, `1.5rem` unless set.
- `brand_logo_collapsed("/logo-mark.svg")` is the smaller mark that takes the monogram's place while the [sidebar](#the-sidebar) is narrowed to its icons.
- `favicon` sets the icon of the panel's tabs, and `touch_icon("/apple-touch-icon.png")` the 180 px square that a phone puts on its home screen.
- `theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))` tints the browser's chrome around the page, such as a phone's status bar, in the color of the mode on screen.
- `manifest()` serves a web app manifest at `{panel}/manifest.webmanifest`, made from the brand name, the panel's path, the touch icon and the theme color, so that the panel installs as an app of its own.

### Design tokens

Halogen draws the panel in its own design system, on shadcn/ui's components and tokens. Its default theme has graphite surfaces under a single cobalt accent, Inter for text and JetBrains Mono for code, and motion that stops when the system asks for less of it. Every color, surface, line, font, radius, shadow, duration, size and layer is a token: a CSS variable with one value for light mode and another for dark, which Tailwind utilities such as `bg-primary`, `text-muted-foreground` and `rounded-lg` read.

- **Colors** keep shadcn's names, such as `--background`, `--foreground`, `--primary`, `--muted-foreground`, `--border`, `--input` for a control's boundary and `--ring` for the focus ring, so shadcn's components draw in the panel's colors as the registry ships them. Halogen adds what shadcn has no name for: `--success`, `--warning`, `--danger`, `--info` and `--gray`, each with its `-foreground`, `-hover`, `-subtle` and `-text` shades, the `--inset` surface, and `--border-strong`.
- **Type** comes in five roles, as utilities: `text-small`, `text-label`, `text-section-title`, `text-page-title` and `text-stat`. Tailwind's own sizes keep their values, so `text-sm` is 14 px on a 20 px line.
- **Layout** sizes the shell and the page: `--page-padding`, `--region-gap`, `--section-gap`, `--section-padding`, `--field-gap-y` and `--field-gap-x`, `--topbar-height`, `--sidebar-width-open` and `--sidebar-width-rail`, `--content-width` (80 rem), `--aside-width` (20 rem), and `--column-min` (14 rem), the narrowest that a column of a bare [`columns(n)`](fields.md#layouts) gets.
- **Layers** stack what doesn't open in the browser's top layer: `--layer-raised`, `--layer-sticky`, `--layer-shell`, `--layer-overlay` and `--layer-toast`.
- **Shape and depth**: the radius scale, from `rounded-sm` to `rounded-4xl`, derives from shadcn's `--radius`, 0.375 rem, and `--elevation-xs` to `--elevation-lg` give the shadows.
- **Density** sets `--control-h`, `--control-h-sm`, `--control-h-lg`, `--hit`, `--row-h` and `--nav-item-h` (see [Density](#density)).

The tokens live in `@halogenhq/core`, so every renderer's stylesheet reads the same ones. In both modes and both densities, text has a contrast of at least 4.5:1 with its background, and every control's boundary and focus ring, like every mark of a chart, has at least 3:1. A [custom theme](#custom-theme) may override any of these variables.

### Brand colors

`colors(Colors::new().primary("#1447e6"))` puts a brand color in place of the default theme's accent. Any opaque CSS color works: a hex value such as `#1447e6`, a name such as `royalblue`, or a function such as `rgb(20 71 230)`, `hsl(225 84% 49%)`, `oklch(0.505 0.2 268)` or `color(display-p3 0 1 0)`. A color outside sRGB keeps its lightness and hue, and gives up chroma until it fits.

The panel derives every shade it needs from that one color, for light mode and for dark. These are the solid fill of buttons, switches and selections, the white or near-black text on that fill, its hover, the subtle background of badges and callouts, and its text on the page. Each shade keeps the brand's hue and chroma. It starts at the lightness of the default theme's matching shade, and grows lighter or darker until its text has 4.5:1 on the theme's surfaces. The primary color also gives the focus ring and the charts' first color, at 3:1. The Forge's accent is the blue of the anvil in its logo.

`success`, `warning`, `info` and `danger` replace the matching colors of `halogen::Color` in the same way, and `gray` replaces the neutral of gray badges, switches and buttons. Surfaces and text keep the default theme's graphite. A translucent color, or text that isn't a CSS color, panics as the panel is built, so a typo stops the boot.

### Fonts

The panel serves Inter and JetBrains Mono itself, as files of its renderer's bundle under `/vendor/halogen-react/assets/`. The bundle's `fonts.css` declares them, and every page links it before its main stylesheet. `font(Font::new("Lexend").url("/fonts/lexend.css"))` sets the panel's text in another family. `mono_font` does so for code and slugs, and `serif_font` sets the theme's serif, the system's unless set.

The panel's Content Security Policy loads fonts and stylesheets only from the panel's own origin. The application therefore serves a font's `@font-face` stylesheet and its files itself, as a Fontsource package ships them. A font installed on the system, or one whose `@font-face` rules are in the custom theme, takes no URL. A family that is empty, or that holds a quote, a backslash, `;`, `{`, `}`, `<` or `>`, panics as the panel is built.

### Light and dark

The user menu offers three themes: light, dark and system. An `appearance` cookie keeps the choice, and the server renders each page in that theme from its first paint, with no script in `<head>`. The system theme follows the browser's client hint. For a browser that sends none, such as Safari or Firefox, the panel uses the color scheme that the renderer detected on an earlier page, so only a first visit may paint light before it turns dark.

`default_theme_mode(ThemeMode::Dark)` sets the theme of users who haven't chosen one, the system's unless set. `without_theme_switcher()` takes the choice out of the user menu, so every page shows the default theme. `without_dark_mode()` shows every page light and `force_dark_mode()` every page dark, and both take the choice away as well.

### Density

`density(Density::Compact)` tightens the whole panel for a team that works through long lists and forms: shorter controls, rows and navigation items, and narrower gaps, so a screen shows more at once. `Density::Comfortable`, the default, gives every control and row its full size. `halogen::Density` sets one attribute on the layout's root, `data-halogen-density`, under which the density tokens take their values, so the application's own components follow it too. On a touch screen, every control keeps a hit area of at least 44 px whatever the density. A table's rows have a density of their own, which each user picks in its [column manager](columns.md#the-viewers-layout).

## Custom theme

The renderer's stylesheet holds the Tailwind utilities that the renderer's own components use, and no others. The application's components are styled with Tailwind utilities too: the custom fields, columns, entries, widgets, render hooks and pages of its [asset modules](plugins.md#asset-modules). They need a stylesheet that holds their utilities as well. That stylesheet is the custom theme: one Tailwind compile of the renderer's stylesheet and the application's components, which the panel loads in place of the renderer's own.

`laravel make:halogen-theme` sets it up from the renderer's template. It writes the entry, `resources/css/halogen/theme.css`, and adds `.theme("/build/halogen/theme.css")` to the panel. The entry imports the renderer's stylesheet, `@halogenhq/react/app.css` for `halogen-react`, and names the application's components as sources:

```css
@import '@halogenhq/react/app.css';

/* Your components and custom elements, whose classes Tailwind compiles beside Halogen's. */
@source '../../js/halogen';
@source '../../../public/halogen';
```

`@halogenhq/react/app.css` is the React renderer's whole stylesheet: Tailwind, `@halogenhq/core`'s preset, which maps the [design tokens](#design-tokens) to utilities and holds the patterns' CSS, the tokens themselves, and the renderer's components as a source, which Tailwind finds wherever npm installed the package. Its first line declares the `ui-sdk` cascade layer. In that layer, UI SDK, the library under the renderer's components, keeps the little CSS those components need, such as the rule that hides a closed popup. The layer declared first ranks below every later one, so each class of Halogen's and of the application's wins over UI SDK's CSS. That holds only while the import is the entry's first rule, so keep it first.

The renderer's stylesheet turns Tailwind's automatic source detection off. The theme compiles the utilities of exactly the directories that its `@source` lines name. These are the two directories where the generators write the application's components: `resources/js/halogen` for the renderer's components, which a build bundles into an asset module, and `public/halogen` for [custom elements](plugins.md#custom-elements), which the panel loads as they are. Tailwind skips a directory that doesn't exist, so the theme builds before either holds a component. A component kept anywhere else needs an `@source` line of its own.

Install the renderer's package and the Tailwind CLI, as `make:halogen-theme` prints. Build the theme into the public directory at each deploy, or with `--watch` while you develop:

```sh
npm install --save-dev tailwindcss @tailwindcss/cli @halogenhq/react
npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify
```

The application's classes read the panel's variables. `bg-primary`, `text-muted-foreground`, `border-border` and `rounded-lg` follow the mode, the `colors` and the fonts, and the `dark:` variant follows the panel's theme. With all the utilities in one compile, Tailwind orders them as in any single stylesheet. A plain class of an application's component never outranks a variant of the renderer's, such as the thicker border of a checked radio button. A second compile beside the first would place its utilities later in the cascade, which is why the theme takes the place of the renderer's stylesheet rather than adding to it.

The theme holds the classes of the renderer's components, so rebuild it after each Halogen update, not only when your own components change. The page loads it at its content hash, as `?id=`, and the hash is part of the panel's Inertia version, so a deploy that changes the theme reloads the pages that browsers hold open. The panel fails to boot when the theme's URL isn't a path in the public directory, or when the file is missing as the server starts. The renderer's fonts keep their own stylesheet beside the theme.

Under its import, the theme may override any token under `:root` and `.dark`, such as `--radius` or `--card`. The panel applies its `colors` and fonts after the theme, so those win for the tokens they set.

The Forge's theme compiles the utilities that its Calendar page and its next-meetup widget use and no Halogen component does, such as the month grid's fixed layout and the height of its days. Those components are TSX sources in `resources/js/halogen`. The theme names that directory as its source, Vite builds the same files into the [asset module](plugins.md#building-the-module), and `npm run build:theme` builds the theme.

### UI primitives

`@halogenhq/react` exports the components that the React renderer builds the panel from. They are shadcn/ui's components in its `ui-sdk-nova` style, on UI SDK (`@ui-sdk/react`), exactly as the shadcn registry writes them, under their shadcn names and with their parts: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox` (with its chips and `useComboboxAnchor`), `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip` and `Icon`. The [design tokens](#design-tokens) give them the panel's look, so a shadcn component that an application adds from the registry matches them unedited.

Their props are UI SDK's, documented in `node_modules/@ui-sdk/react/docs` and at [ui-sdk.dev](https://ui-sdk.dev). Each composes through `render`, as in `<Button render={<a href="/calendar" />}>`, and none needs a provider. Popovers, menus, selects, tooltips and dialogs render where they are declared and open in the browser's top layer, with no portal. No ancestor's `overflow-hidden` clips them, and no `z-index` has to lift them.

Above the primitives, the package exports the patterns that the panel composes its pages from, so an application's pages read as the panel's own:

| Pattern | Draws |
|---|---|
| `PageHeader` | A page's breadcrumbs, then its title and description beside its actions, which sit under the title when the row lacks room. |
| `Section` | A region under a heading: a card, a tighter card, or its content alone, which lays out by its own width. |
| `Toolbar` | A row of actions with a primary one at its end, which moves the actions that don't fit, by measured width, into a "More" menu. |
| `ActionButton` | An action's button in one of the schema's colors: filled, outlined, or its text alone. |
| `FilterTrigger` | Filters behind one button that counts the active ones, in a popover, or a sheet on a phone, with the active filters as chips that remove them. |
| `SelectionBar` | The bar that takes a list's toolbar's place while records are selected, with the count, the bulk actions and Clear. |
| `EmptyState` | An icon, a heading, a description and an action, where a list or a region holds nothing. |
| `Banner` | A message across a region in a tone, with its icon, title, text and actions. A warning or a danger banner is an alert, which screen readers read as it appears. |
| `DescriptionList` | Labels and their values, stacked, and side by side once the list has the room. |
| `StickyActionBar` | A form's buttons, held at the bottom of the window while the form scrolls, with the toasts rising above them. |
| `StatusBadge` | A record's state in a color's subtle tint, with an icon before it. |
| `ResponsiveDialog`, `ResponsiveDialogContent` | A dialog centered in the window from its `sm` breakpoint up, and a sheet from the bottom of the screen below it. |

`useIsBelow('sm')` tells a component whether the window is narrower than one of the theme's breakpoints, `sm`, `md`, `lg` or `xl`, from its first render, for the rare choice that the window rather than a container decides, such as a sheet in place of a popover on a phone. Everything else follows its container through Tailwind's container queries.

The page's import map hands a React asset module the panel's own copy of the package. The application's React components therefore match the panel in both modes, in its accent and in its density, without a copy of shadcn/ui of their own. Their classes are the renderer's, so they are styled with or without a custom theme. [React components](plugins.md#react-components) builds a module with these components. The Forge's Calendar draws its month in a `Section`, with a `StatusBadge` for each kind of event and an `EmptyState` for a month without any, and its next-meetup widget lists the meetup's facts in a `DescriptionList`.

### CSS hooks

The panel marks its main parts with attributes whose names and places hold from one release to the next and under every renderer. A theme can restyle those parts without relying on a renderer's markup:

| Attribute | Marks |
|---|---|
| `data-halogen-layout` | The root of the layout, around the sidebar and the page. |
| `data-halogen-navigation` | The navigation, in the sidebar or the topbar. |
| `data-halogen-page-header` | A page's heading, with its header actions. |
| `data-halogen-table` | A table with its tabs, search, filters and pagination: a resource's list, a relation manager's, a table widget's or a schema page's. |
| `data-halogen-form` | A form's grid of fields. |
| `data-halogen-chart-labels` | Each label along a [chart](#charts)'s category axis: the buckets of a trend, the groups of a partition, or the points around a radar. |

```css
[data-halogen-page-header] h1 {
    font-family: var(--font-serif);
}
```

The Forge's charts count back from the day its tests run, so its screenshot tests hide their dates with `[data-halogen-chart-labels] { visibility: hidden }`.

## Icons

The panel draws lucide's icons, which `halogen::Icon` names, as `Icon::Newspaper`. They follow the lucide release whose icon list the schema tracks, and the renderer's lucide package draws them. In a few places the panel picks an icon itself, and each of those places has a name. `icons([(IconAlias::DashboardNavigationItem, Icon::Anvil)])` replaces such an icon with another lucide icon, or with one that the application's asset module registers. The Forge gives its home dashboard's item, the first of its sidebar, lucide's anvil, which echoes the anvil of its logo in the line of the panel's other icons.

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

`Icon::custom("brand-mark")` names an icon that an asset module registers with `registerHalogenIcon` from `@halogenhq/core/registry`. The module gives the icon as an icon node, in the format of lucide's `icon-nodes.json`: the elements of its SVG, each a tag with its attributes, on lucide's 24 by 24 grid. An icon node is data rather than a component, so every renderer draws it as it draws lucide's icons, at their size and in the color of the text around it. A custom icon goes wherever a lucide icon does: a place in the table above, a navigation item or group, a cluster, an action, a column, an entry or a stat. Its name is kebab-case, which the compiler checks in a `const` and the panel checks at run time everywhere else. An icon that no module registers leaves an empty space of an icon's size, and registering one name twice throws.

A mark that lucide lacks, such as a logo's, is registered once and drawn in the color of the text around it, like the panel's own icons. This one is filled rather than stroked:

```js
import { registerHalogenIcon } from '@halogenhq/core/registry';

registerHalogenIcon('brand-mark', [
    ['path', { d: 'M4.5 7.5h15v3H15V21H9V10.5H4.5z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M6 3h12l1.5 3h-15z', fill: 'currentColor', stroke: 'none', opacity: 0.55 }],
]);
```

## Navigation

The navigation lists the places of the panel that the user may open: its dashboards, resources, schema pages, custom pages and clusters, and the links that the panel adds. It lives in the sidebar, unless the panel moves it into the [topbar](#the-navigation-in-the-topbar) or [leaves it out](#without-navigation). Every item shows only to the users who may open what it leads to, so the navigation never offers a page that answers `403`. In a panel with [tenants](#tenancy), the items lead under the current tenant, whose [menu](#the-tenant-menu) heads the sidebar, and a page outside any tenant, such as the one that registers a tenant, shows none. A guest of a panel with [guest access](#guest-access) sees the items of the resources and links that guests may open.

### The sidebar

The sidebar opens with the home dashboard. The resources, pages, clusters and other dashboards follow, in the order the panel registers them, sorted into the groups that their `navigation_group` names. When the [home page](#the-home-page) is a URL rather than a dashboard, there is no Dashboard item.

A group is a value of a type that the application owns, usually an enum that derives `halogen::HasLabel`, so a misspelt group fails to compile instead of adding a stray heading. The Forge's groups are its desks, `Desk::Newsroom` to `Desk::Administration`. `navigation_groups([..])` declares the groups in the order they show, each a `NavigationGroup` with an optional `icon`:

- `collapsible()` lets a group fold under its heading, and `collapsed()` starts it folded. The browser remembers which groups each user folded.
- A group with an icon shows it beside its heading, and its items then go without theirs.
- A group that a resource names but `navigation_groups` doesn't declare comes after the declared ones, with no icon.

Within a group, the items with a `navigation_sort` come first, the lowest first, and the rest follow in the order the panel registers them. `navigation = false` keeps a resource or a page out of the navigation, and its URLs go on working. A page that several panels show takes its label, group and sort in each from its [registration](#pages-in-several-panels) there, and leaves its group out in a panel whose registration says `without_navigation_group()`. The profile and the tenant's pages have no item, since the user menu and the tenant menu link to them.

The sidebar is a navigation landmark, and the link to the current page is marked as current. On every page, the first stop of Tab is a "Skip to content" link, which takes the focus past the sidebar to the page's heading. The toggle in the bar above the page, or `Ctrl`/`⌘`+`B`, narrows the sidebar to a rail of icons, and a cookie keeps it narrow on the user's later visits. On the rail, a group with an icon becomes one menu of its items, a badge shrinks to a dot, and `brand_logo_collapsed` takes the logo's place.

`sidebar(Sidebar::new()..)` changes how the sidebar behaves:

- `fully_collapsible()` hides it entirely instead of narrowing it, and `without_collapsing()` keeps it open without a toggle.
- `width(..)` and `collapsed_width(..)` take CSS lengths.
- `breakpoint(ScreenSize::Md)` sets the window width under which the sidebar opens over the page, `ScreenSize::Lg` unless set (see [Layout](#layout)).

### Links and badges

`navigation_item(NavigationItem::new("Analytics").url(..))` adds a link to something that is neither a resource nor a page, with an `icon`, a `group`, a `sort` and `open_url_in_new_tab()`:

- `visible(AdminPolicy::view_analytics)` shows the item only to the users whom the policy method allows, and to guests only when the method takes `Option<&User>`.
- `url_using(|user| ..)` works the URL out for each user, or from a typed target, as The Forge's "New post" item does with `PostResource::url(ResourcePage::Create)`, which follows the request's tenant. A guest has no user to work it out for, so they don't see the item.
- `active_icon(..)` gives an item another icon while its page is open, such as a filled shape of its icon.

An item without a URL fails the boot. A link written as a path, such as `url("/admin/posts")`, leads to that path whatever the request's tenant, so a link to one of the panel's own pages takes a typed URL through `url_using`.

Badges count what waits behind an item: a resource's [navigation badge](resources.md#labels-urls-and-navigation), a schema or custom page's `navigation_badge`, or the badge that a panel gives the page with [`PageOptions::navigation_badge`](#pages-in-several-panels), and an item's `badge(|user| async ..)`. They load after the page, so a slow count never holds it up, and `Badge::tooltip` says what a badge counts. A badge of a tenant-owned resource counts the current tenant's records, and one that counts in code of its own reads the same scope through `PostResource::scoped_query(&user)`. In a panel that [broadcasts](#live-widgets-and-badges), a resource's badge also reloads as its records change. A guest's sidebar shows no badge.

### Items under items

An item may stand under another. The sidebar shows it among the parent's children, indented below the parent and always open. The Forge files its posts under categories, so its newsroom finds Categories under Posts:

```rust,standalone_crate
# use app::*;
use halogen::{NavigationItem, Panel};

use crate::admin::resources::{CategoryResource, PostResource};
use crate::models::User;
use crate::policies::AdminPolicy;

/// The Forge's newsroom, with Categories under Posts.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<PostResource>()
        .resource::<CategoryResource>()
        .navigation_item(NavigationItem::resource::<CategoryResource>().parent_item::<PostResource>())
}
# fn main() {}
```

`NavigationItem::resource::<CategoryResource>()` is the item of a resource that the panel registers, and `NavigationItem::page::<SettingsPage>()` that of a page or a dashboard. Added with `navigation_item`, it takes the place of the item that the resource or the page shows by itself. It keeps that item's label, icon, group, sort and badge unless it sets its own, and it still shows only to the users whom the resource's `view_any`, or the page's policy, allows. `parent_item::<PostResource>()` puts any item under the item of a resource or a page, whether that item is the resource's own or one that `navigation_item` gives it.

A child sits in its parent's group, and the navigation nests one level, so a parent is under no other item. Each of these fails the boot, naming the item:

- a parent that the panel doesn't register;
- a parent in another group;
- a parent that is itself a child;
- an item that is its own parent;
- two items for one resource or page.

A user whom the parent's policy hides it from sees the child in its own place in the group. On the rail of a narrowed sidebar, the children have no room: the parent shows as current while a child's page is open, and a group's menu lists each parent's children after it.

### Clusters

A cluster gathers resources and pages that belong together under one item of the navigation, with a path, a breadcrumb and a [sub-navigation](#sub-navigation) of their own. The Forge's editors look after the website from three places: the redirects that keep its old links working, its settings, and the page that checks where a reader's link leads. They move between the three as one task, so the three share the Website item of the Administration desk:

```rust,standalone_crate
# use app::*;
use halogen::Icon;

use crate::admin::navigation::Desk;

/// What keeps the magazine's website working: its redirects, its settings and the link checker.
#[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
pub struct WebsiteCluster;
# fn main() {}
```

`#[halogen::cluster]` turns a unit struct into a cluster. Its `slug` and `title` come from the type's name without `Cluster`, here `website` and "Website", unless given. Its `navigation_label` and `breadcrumb` are its title unless given. `navigation_icon`, `navigation_group` and `navigation_sort` place its item, as a resource's arguments place the resource's.

A resource joins the cluster with `#[halogen::resource(cluster = WebsiteCluster)]`, and a schema page with `#[halogen::page(cluster = WebsiteCluster)]`. Custom pages and dashboards join none. The cluster needs no registration of its own: the panel adds it with the first member that it registers. A plugin's resources and pages may join one of the application's clusters, as The Forge's Redirects plugin puts its redirects and its link checker in the Website cluster (see [Writing a plugin](plugins.md#writing-a-plugin)).

- **The item.** The cluster's item stands for its members, which have no items of their own. It shows to a user who may open at least one of them, and is current on each of their pages. The members' navigation badges don't show.
- **The path.** The cluster's path, `/admin/website`, or `/admin/forge/website` under a tenant, leads to the first member that the user may open, and answers `403` to a user who may open none.
- **The members' URLs.** Each member lives under that path, as `/admin/website/redirects` and `/admin/website/settings`. A member resource's slug is that whole path, `website/redirects`, and every URL that the resource or the page builds of itself follows it.
- **The members' pages.** Each member's pages start their breadcrumbs with the cluster's crumb, which leads to the cluster's path, and show the cluster's sub-navigation beside their content.

The cluster's sub-navigation lists the members that the user may open: a resource under its `view_any`, and a page under its policy. They come in the order of their `navigation_sort`, lowest first, and then in the order the panel registers them, the resources before the pages. A member with `navigation = false` stays out of the list, and its URLs go on working. The Forge's editors move from the redirects to the settings and to the link checker. An author, who only reads the settings, finds Settings alone under the Website item.

The panel won't boot in these cases:

- two clusters share a slug;
- a cluster's slug is a resource's, a page's, or one of the panel's own paths, such as the login's;
- a cluster's navigation label or breadcrumb is empty;
- a [nested resource](resources.md#nested-resources) joins a cluster, since it lives under its parent's record.

A [record page](resources.md#record-pages) shows in its record's sub-navigation, and joins no cluster. `laravel make:halogen-cluster Website` writes `WebsiteCluster` into `src/admin/clusters/website.rs`, declares the module, and prints the arguments that join a resource or a page to it.

### Sub-navigation

A sub-navigation links the pages that belong together, beside the content of each of them. A panel has two kinds:

- a record's, which its resource's `record_sub_navigation` lists: its View and edit pages, its record pages, its relation pages and the lists of the resources nested under it (see [A record's pages](resources.md#a-records-pages));
- a [cluster's](#clusters), which lists the cluster's members.

Both are drawn alike, as a navigation named Pages, with the open page marked as current. Each lists only what the user may open, so none of its links leads to a refusal.

`sub_navigation_position(SubNavigationPosition::Top)` sets where every sub-navigation of the panel shows:

- `SubNavigationPosition::Start`, unless set, as a column at the start of the content, beside it;
- `SubNavigationPosition::End`, as a column at the end of the content;
- `SubNavigationPosition::Top`, as a row of links above the content.

Under the `lg` breakpoint, a sub-navigation is always a row above the content, which scrolls sideways when its links don't fit.

### The navigation in the topbar

`top_navigation()` moves the navigation into the bar above the page, as a row after the brand. The Dashboard and the items without a group come first, as links. Each group follows as a button that opens a panel of its items, with a parent's children under it. The button of the group that holds the current page shows as current. Under the sidebar's breakpoint, the row gives way to the toggle, which opens the sidebar over the page with the same navigation. The bar has no room for the breadcrumbs, so they head the page's content, above its heading. The tenant menu sits at the start of the bar, and the user menu and the bell at its end. The Forge's contributors' portal, whose few items fit in one row, draws its navigation there.

### The topbar

The bar above the pages, as high as `--topbar-height`, sticks to the top of the window as the page scrolls. It starts with the sidebar's toggle and the page's breadcrumbs, and ends with a search field, the bell of the [database notifications](#database-notifications) and the [user menu](#the-user-menu) as the user's avatar. The search field shows the hint of its shortcut, ⌘K or Ctrl+K, and opens the [command palette](#command-palette); in a window narrower than `md` it keeps its icon alone, named by its label.

`without_topbar()` leaves out the bar above the pages. The breadcrumbs then head the page's content, after the sidebar's toggle, and the user menu and the bell sit at the foot of the sidebar.

### Without navigation

`without_navigation()` leaves the navigation out altogether. There is no sidebar, and the bar above the page holds the brand, the breadcrumbs, the bell and the user menu. The pages keep their URLs and their policies. It suits a panel of a few pages that link to each other.

The topbar and the navigation leave each other room, so the boot fails for each of these pairs:

- `top_navigation()` with `without_topbar()`, since the navigation would have no bar to show in;
- `top_navigation()` with `without_navigation()`;
- `without_navigation()` with `without_topbar()`, which would leave the user menu no place.

### The navigation of each user

`navigation_using(|builder, user| ..)` builds the navigation for each user, in place of the one that the panel builds from its resources, pages, groups and items. `builder.items([..])` adds items without a group, which lead. `builder.group(NavigationGroup::new(Desk::Newsroom), [..])` adds a group with its items. Both show in the order the closure adds them:

```rust,standalone_crate
# use app::*;
use halogen::{NavigationGroup, NavigationItem, Panel};

use crate::admin::navigation::Desk;
use crate::admin::pages::SettingsPage;
use crate::admin::resources::{PostResource, StaffResource};
use crate::models::{Role, User};
use crate::policies::AdminPolicy;

/// A panel whose administrators alone find the Administration desk in their navigation.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<PostResource>()
        .resource::<StaffResource>()
        .page::<SettingsPage>()
        .navigation_using(|builder, user: &User| {
            let builder = builder.items([NavigationItem::resource::<PostResource>()]);
            match user.role {
                Role::Admin => builder.group(
                    NavigationGroup::new(Desk::Administration),
                    [NavigationItem::resource::<StaffResource>(), NavigationItem::page::<SettingsPage>()],
                ),
                _ => builder,
            }
        })
}
# fn main() {}
```

The closure decides what a user's navigation offers, never who may open a page. The items of resources and pages keep their policies, and every item keeps its `visible`. An item that names a resource or a page that the panel doesn't register fails the request that builds the navigation. The closure runs once for each user, role, tenant and language, and the browser keeps what it built from page to page, as it keeps the panel's own navigation. A guest has no user to build for, and sees the panel's own navigation.

### The user menu

The user menu opens from the user's avatar at the end of the bar above the page, and shows the user's name, the choice of theme and the logout. `user_name` shows another name than the model's `name`, and `user_avatar` gives the URL of an image to show in place of the user's initials. `user_menu_position(UserMenuPosition::Sidebar)` moves the menu to the foot of the sidebar, with the user's name beside the avatar, and a panel `without_topbar()` keeps it there. It stays in the bar when the navigation is in the topbar or left out. `without_user_menu()` removes the menu.

`user_menu_items([..])` adds a group of items above the choice of theme, one group for each call, with a divider between groups. An item is one of two kinds:

- a link, with an `icon`, a `color`, `open_url_in_new_tab()` and a `visible` of its own, such as The Forge's "Contributor portal", which leads its writers from `/admin` to `/write`, or a link into another panel's page built with `url_in`;
- a typed `UserMenuAction`, added with `MenuItem::action::<ClearMyDrafts>()`. It runs for the user at `{panel}/user-menu/actions/{name}`, after its confirmation or its modal if it has one (see [User menu actions](actions.md#user-menu-actions)). The Forge's writers clear their drafts with one when they start their pitches over.

A [profile](#authentication-pages) page heads the menu under its navigation label, and the [translations](#languages) word the theme choice and the logout. In a panel with [tenants](#tenancy), the menu and its actions work under the current tenant, and on a page outside any tenant the menu leaves the profile out.

Logging out clears what the browser keeps for the panel under `halogen:` in its storage: the lists' last queries, the dashboards' [remembered filters](#dashboard-filters), the tables' column layouts, the folded sidebar groups and the [recent records](#command-palette). The next person at that browser sees none of it. The views that a user saves of the lists live in the application's database rather than the browser, and wait for their next login (see [Saved views](#saved-views)). The switch for single-key shortcuts in the [shortcut sheet](#keyboard-shortcuts) keeps its setting, since it belongs to whoever sits at the keyboard rather than to an account.

## Layout

In a wide window, a page's content stays centered under a bar that spans the whole width. `max_content_width` caps how wide the content grows, with a `halogen::Width` from `Width::Small` (24rem) up to `Width::SevenExtraLarge` (80rem, 1280 px), the default, or `Width::Full` for no cap. [Modals](actions.md#modals-and-input) take their widths from the same scale. A page can choose its own width:

- a resource, with `#[halogen::resource(max_content_width = Width::Full)]`;
- a schema page or a record page, with the same argument to `#[halogen::page]`;
- a [custom page](plugins.md#custom-pages), with `const MAX_CONTENT_WIDTH`.

The Forge gives the whole window to its posts and its meetups, the lists with the most columns, and to its month calendar. `simple_page_max_content_width` sets the width of the account pages, the login, sign-up, password reset, email verification and password confirmation among them, `Width::Small` unless set.

Every page of the layout has the same header: the page's heading, with its actions in one row beside it. One action is primary and filled, at the row's end: the list's New button, the View page's Edit, or a schema or custom page's first action with a color. The others are outlined, and those that don't fit as the window narrows move into a "More" menu, by measured width, with the destructive ones, such as Delete, apart at its end. A create or edit page has no primary header action, since its Save is primary. The actions belong to a resource, a [schema page](#schema-pages), a [dashboard](#more-dashboards) or a [custom page](plugins.md#header-actions). The server authorizes them for the user, and the renderer draws them, whatever renders the rest of the page. A resource's pages take their titles and headings from its labels and the record's title, in the catalog's words (see [Titles and headings](resources.md#titles-and-headings)), and a schema page words its own. A page with a [sub-navigation](#sub-navigation) shows it beside its content, at the panel's `sub_navigation_position`.

The shell lays out by the window's width, and everything inside a page by the width of its own region, its [container size](fields.md#layouts), so a form, a table or a widget looks the same in a page, a modal, an aside and a dashboard's column. The shell adapts from a desktop to a phone:

- Under the `lg` breakpoint (1024 px), the sidebar leaves the page and opens over it from its toggle, with a close button, so a tablet held upright gets the page at its full width. `sidebar(Sidebar::new().breakpoint(ScreenSize::Md))` moves that point, with a `halogen::ScreenSize` of `Sm`, `Md`, `Lg` or `Xl`, whether or not the sidebar collapses. A navigation in the topbar gives way to the same sidebar under that point.
- The bar above the page sticks to the top as the page scrolls, and a table wider than its region scrolls sideways within its own box.
- A heading too long for one line wraps, and the header's actions move into its "More" menu as they stop fitting. The [breadcrumbs](#breadcrumbs) end in an ellipsis rather than wrap.
- Under `sm` (640 px), the breadcrumbs give way to a single link back to the first crumb that leads somewhere, such as "Back to Posts". Dialogs rise from the bottom of the screen as sheets, on a phone and in a narrow desktop window alike. Toasts center along their edge, and the [database notifications](#database-notifications) drawer spans the screen's width.

### First paint and visits

A page paints before the renderer's script has loaded. The server writes a frame of the layout into the page's HTML from the props it already holds:

- the sidebar, with the brand name and the navigation that the user may see, narrowed if the user left it narrowed, which the server reads from the sidebar's cookie, at the sidebar's widths and breakpoint;
- the bar above the page;
- pulsing placeholders where the content goes.

The account pages get a card of placeholders instead. The frame uses the [design tokens](#design-tokens) and nothing else, so it looks the same whichever renderer takes over. On a slow connection, the user sees the frame while the script downloads, and the page takes its place as soon as the script renders. Screen readers skip the frame, and its placeholders hold still when the system asks for reduced motion. An error page has no frame, since its layout depends on whether the panel admits the user.

From then on, a visit loads only the next page's props:

- A navigation link prefetches its page while the pointer rests on it. A table row prefetches its record's page as the mouse button goes down, so a pointer that sweeps across a list starts nothing.
- A list's Create button paints the empty create form at once, from the resource's form that the list already holds, while the server sends the rest, such as the header's actions. Anything the user types in the meantime stays in the form.
- After a visit to another page, the focus moves to its heading, and screen readers announce its title, as after a full page load. A visit that keeps the URL, such as a sort or a save that fails validation, leaves the focus where it was.
- The navigation in the topbar loads the first time a page shows it, so a panel with its navigation in the sidebar never downloads it. So does the tenant menu, in a panel with tenants alone.
- A link to another origin, such as another tenant's host under [tenant domains](#tenant-domains), loads its page in full, since a visit can't cross origins.

## Command palette

`⌘K` on Apple devices, and `Ctrl+K` everywhere else, opens the command palette from any page of the panel, even while a field has the focus. Typing narrows the list, and Enter or a click runs the highlighted item. The palette lists, in order:

- **Recent records**: the last five records whose edit or View page the user opened, the newest first, each with its model's label. The browser keeps only their titles and keys, for the user who opened them and the tenant they were under, and forgets them at logout.
- **Actions**: "Create {model}" on a list whose policy lets the user create, and the page's shortcuts, which are the header actions that declare [key bindings](actions.md#key-bindings) and the form's save. Each shows its keys, and is disabled while it can't run.
- **Pages**: the home dashboard and the navigation's items, under their groups' labels. The server has already left out whatever the user may not open, so the palette never offers a resource that the user can't list. An item that opens in another tab does so from the palette as well. A list opened from here opens on the user's default [saved view](#saved-views), when they have one.
- **Records**: what the [global search](resources.md#global-search) finds in the resources that opt in, a group for each resource under its plural label, each record with its title, its details and its URL actions.
- **Help**: the keyboard shortcuts, another way into the [shortcut sheet](#keyboard-shortcuts).

The filter matches loosely, on the typed letters in order rather than on whole words, against each item's label, a record's model and a page's group, so "post" finds the recent posts by their model. The records come from the server: once the user stops typing for 500 ms, the palette asks `{panel}/global-search` for them, under the current tenant in a panel with [tenants](#tenancy), and a status line says how many it found. The server searches only the resources whose policy lets the user list their records, under each resource's query scope and the tenant's, and returns only the records that the user may view or edit, so the palette shows nothing that the lists and the record pages wouldn't. An action run from the palette opens its modal, if it has one, once the palette has closed, and the focus moves into the modal. The palette searches for logged-in users alone, so a guest's palette lists pages and no records, and so does a page outside any tenant.

Three options shape it:

- `global_search_key_bindings([..])` sets the shortcuts that open the palette, `[KeyBinding::primary(Key::K)]` unless set. The top bar's search field shows the first. The panel fails to boot without one, since the palette is how the keyboard reaches the panel's pages.
- `global_search_debounce(Duration::from_millis(300))` sets how long the palette waits for the user to stop typing before it searches the records, at most 5 seconds.
- `without_global_search()` leaves the records out of the palette, whichever resources opt in, and keeps its pages and actions.

The palette and the sheet load the first time the user opens them, so a page where neither opens never downloads them.

## Keyboard shortcuts

`?` opens the keyboard shortcut sheet. It lists, section by section, the shortcuts that can run at that moment. Each shows its keys the way the user's platform writes them, as The Forge's Publish reads `⌥⇧P` on a Mac and `Alt+Shift+P` elsewhere, and spelled out in full for screen readers:

- **Panel**: the keys of the command palette and of the sheet itself.
- **This page**: the page's own shortcuts. These are the header actions that declare [key bindings](actions.md#key-bindings) and, on create and edit pages, `⌘S` or `Ctrl+S`, which [saves the form](resources.md#saving-the-form). A table row's actions run on the row that has the focus, so when a row has it as the sheet opens, the sheet lists those too, marked as row actions.
- **Rows of the table**: on a page with a table, the keys that move from row to row, open the focused row's record and select it (see [Rows and selection](columns.md#rows-and-selection)).

Shortcuts with `⌘`, `Ctrl` or `Alt` run even while a field has the focus. A single-key shortcut is a character key without those modifiers, such as The Forge's `a`, which approves the focused comment. It doesn't run while the user types in a field. The page's shortcuts wait while a dialog is open, and a key that the focused control handles itself, such as Escape or an arrow key in an open menu, stays with that control.

The sheet has a switch that turns single-key shortcuts off altogether, for users who dictate to the browser or press keys by accident (WCAG 2.1.4). `?` is a single-key shortcut itself, so while they are off, the palette's Help item opens the sheet. An action bound to a single key and to a combination keeps the combination. The browser remembers the choice from one login to the next. The keys of a table's rows stay on, since they act only while a row has the focus.

The panel checks key bindings as it boots. These fail the boot, naming the actions (see [Key bindings](actions.md#key-bindings)):

- two actions of one page with the same binding;
- an action that takes `⌘K`, `?`, or `⌘S` on a create or edit page;
- a binding that the browser can't match on every keyboard.

## Errors and breadcrumbs

A user whom the panel admits sees a failed page inside the panel's layout: a record that doesn't exist (`404`), an edit page that the policy refuses (`403`), or a download that has [expired](#uploads-exports-and-imports) (`410`). The navigation stays, and the breadcrumbs lead to the navigation item that the URL falls under. The page shows a message for the status, which for a `403` is the policy's own message and for a `410` says what expired, with links back and to the panel's [home page](#the-home-page). A member of a panel with tenants who belongs to none yet meets this page too, with the message that they [wait for a tenant](#where-a-member-lands). Anyone else gets a standalone error page, which offers a guest the login.

### Toasts

A toast reports how a write went. It shows its status's icon, a title, a body, its actions and a close button, and a [color](actions.md#results-and-notifications) can tint its background. A response shows every toast that its request sent, in order, such as a create's "Created." beside the toast of a hook that mailed the subscriber just created. A danger toast among them is announced at once, interrupting whatever the screen reader was saying. The application's own React components add toasts to the same stack with `toast` from `@halogenhq/react` (see [Toasts](actions.md#toasts)).

A save that fails stays on its form, and shows a toast rather than an error page. So does a request that the server refuses before the panel sees it, which Inertia would otherwise show in a dialog of its own: a method that the route doesn't accept (`405`), a body over the limit (`413`), or a timeout (`503`). Failures of the network itself have the toasts of [Drafts and network failures](#drafts-and-network-failures).

Toasts stack at the bottom of the window, at its end from `sm` up, which is the right edge in a left-to-right language, in a region that screen readers know as Notifications. On a create or edit page, they rise above the form's sticky bar of buttons, so Save stays in reach while a toast shows. `notifications_position(NotificationsPosition::TopCenter)` puts them at the top or the bottom edge, at its start, center or end, which follow the writing direction.

`error_notification(StatusCode::PAYLOAD_TOO_LARGE, "Too large to save", "..")` words a status's toast in the application's own terms, as The Forge does to tell its writers how large a photo may be. An error that carries a message for the user, such as a policy's refusal, keeps its message. A server error's toast says only that the save failed. With `APP_DEBUG` on, it adds the error's message and the file, line and column it came from, so a developer finds it without opening a log. `without_error_notifications()` turns these toasts off, and each failure then renders as it would without them: a failed save as the error page, an expired page as the framework's `403` with its `X-CSRF-Error: token-mismatch` header, and a refused request in Inertia's dialog. The toast of an expired page keeps Halogen's wording, since a status's wording of `403` speaks of a denial.

### Breadcrumbs

The breadcrumbs are a trail that ends at the current page. They sit in the bar above each page. They head the page's content instead when the bar holds the [navigation](#the-navigation-in-the-topbar), or when the panel has [no bar](#the-topbar). On a phone, a link back to the first crumb stands in for them (see [Layout](#layout)).

- The pages of a [cluster's](#clusters) members start the trail with the cluster's crumb.
- A record's pages start it with the resource's list and the record. On an edit page, the record's crumb leads to its View page when the user may view it.
- A lone crumb that would only repeat the heading is dropped.

The words of a resource's crumbs come from the panel's catalog (see [Titles and headings](resources.md#titles-and-headings)), and every crumb's link follows the request's tenant. `without_breadcrumbs()` removes the breadcrumbs from every page.

## Drafts and network failures

A resource's create and edit forms keep what the user typed and hasn't saved in the page's entry of the browser's history. The user may return to the form through the history, with Back or Forward or from another site. The form then opens with those changes and the notice "Restored unsaved changes". Its Discard button starts the form over, from the record on the edit page and from the defaults on the create page. A reload starts the form over too, since Inertia drops a page's remembered state when it reloads.

A draft never holds a password, a file upload, or a repeater or builder that holds either, so no secret enters the history. A save forgets the draft unless it fails, and a later version of the record, saved by anyone, discards it. With the panel's [history encryption](security.md#history-encryption), the browser keeps the draft encrypted, and a logout makes it unreadable. `without_history_encryption()` leaves it in the history as plain data. A [collaborative field](#working-together) keeps its draft on the server instead, shared by everyone in its document.

The network's own failures are reported as well:

- As long as the browser is offline, every page shows a banner under its top bar, in a status region that screen readers announce.
- A visit whose page fails to load, such as one from the sidebar, shows a toast with a Retry button that repeats the visit.
- Any other write that the network fails, a form's save apart, shows a toast that says nothing was saved, with no retry, since a write can't always be repeated safely.
- A form's save that the network fails keeps everything the user typed, and says "Not saved, you're offline", with a Retry button. When the browser is back online, the form saves again by itself, once, and the [version check](resources.md#stale-saves) keeps that late save from overwriting one made in between.

A background reload, such as a widget's poll or a [live](#realtime) list's, fails quietly under the banner. `unsaved_changes_alerts()` asks users to confirm before they leave a form with unsaved changes, so that none leaves one by mistake (see [Writes](#writes)).

## Form defaults

`form_defaults(FormDefaults::new()..)` sets how the fields of the panel's forms behave when a field doesn't say. The defaults apply to every form that a logged-in user opens: those of resources and relation managers, of schema pages, record pages and the profile, of action modals, and the dashboards' filters. `FormDefaults::new()` holds the defaults of a panel without the call, and each method changes one of them:

- `without_seconds()` takes the seconds out of every `DateTimePicker` and `TimePicker`, so users set times to the minute. A picker's `seconds()` puts them back, and its `without_seconds()` takes them out of one picker in a panel that shows them (see [Dates and times](fields.md#dates-and-times)). The Forge schedules its posts, meetups, agenda slots and issues to the minute.
- `without_trim()` keeps the whitespace at either end of what users type. Otherwise, a `TextInput`, a `Textarea` and a `TagsInput` trim their text before the form validates it. A value of nothing but spaces then fails `required`, and the spaces around a pasted value never reach the database. A field's `trim()` and `without_trim()` override the panel, and a password is never trimmed (see [Trimming and stripping](fields.md#trimming-and-stripping)).
- `live_validation()` validates each field on the server as soon as the user leaves it after a change, with a Precognition request that writes nothing, so its error shows before the form is submitted. It applies to the forms of resources, relation managers and schema pages. An action's modal leaves its fields to the run. A field's `without_live_validation()` leaves that field to the save, and its `live_validation()` validates one field this way in a panel that doesn't (see [Validating as the user goes](fields.md#validating-as-the-user-goes)). The Forge checks only its two unique values as the user goes, a category's slug and a staff member's email, so it keeps the panel's default and sets those two fields one by one.

A field's own modifier always wins over the panel's default. The forms of the lists and View pages that a [guest](#guest-access) opens take the panel's defaults too. A form built outside a request takes the defaults of `FormDefaults::new()`, as do the account pages' forms, whose login is trimmed whatever the panel sets, and any form that a test or a console command builds.

## Languages

Halogen's interface speaks English, from its `en` catalog, [`resources/lang/en.json`](../resources/lang/en.json). `translations(locale, json)` teaches it another locale, or, given `en`, rewords some of its English messages. The JSON maps catalog keys to messages, as `{ "resources.created": "Đã tạo." }`. A key that the JSON leaves out falls back to English, and a key that the catalog doesn't have, such as a misspelt one, fails the boot. A plural message takes one key for each CLDR category (`key.one`, `key.other`, …), as the login's wait does with `auth.throttled.one` and `auth.throttled.other`. The `layout.direction` message, `ltr` or `rtl`, sets `<html dir>`. The tenancy messages are among the keys, such as `tenancy.waiting`, which a member of no tenant reads, and `tenancy.billing.unsubscribed`. The Forge loads its Vietnamese with `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))`.

`locale("vi")` sets the panel's locale, `en` unless set, which needs messages from Halogen or from `translations`. Each panel has its own, so The Forge's contributors' portal speaks Vietnamese beside a staff panel that follows each member of staff. `locale_using(|request, user| ..)` chooses a locale for each request, from the user's settings, the `Accept-Language` header or anything else in the request. When it returns `None`, or a locale without messages, the request gets the panel's locale. A regional tag without messages of its own reads its language's, so `vi-VN` reads `vi`. The Forge serves each member of staff in the language they chose, and a guest in the browser's first language. The locale also writes the panel's numbers and dates (see [Numbers and dates](#numbers-and-dates)).

Halogen's catalog holds Halogen's own words. The labels in the application's builders are the application's, and a label given as text, such as `label("Starts")`, reads the same in every locale. An application in several languages keeps its words in a catalog of its own:

- an enum that derives `Catalog`, with a variant for each key;
- each locale's messages as a flat JSON object, in the format of Halogen's catalogs.

A variant's key is its name in snake case, unless `#[key("..")]` names another. The builders take a variant wherever they take a label, so the compiler checks every key, and the panel renders the message in the request's locale, falling back to `en`:

```rust,standalone_crate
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

The messages usually live in files, as `en = include_str!("../lang/newsroom/en.json")`. `.catalog::<Newsroom>()` registers the catalog, and the boot checks it against the panel's locales, `en` and those that `translations` adds. The boot fails when the catalog has no messages for one of the locales, when a locale lacks a key's message, or when the messages hold a key that the enum doesn't declare, such as a misspelt one.

Fields, columns, filters, table tabs, entries, export columns and actions all take a catalog key as their label, which each request words in its own locale: the portal's `SubmitForReview` button reads "Gửi biên tập viên duyệt" from its `Portal` catalog. The application's own code reaches the same messages, in the request's locale, through a key's `Display` or its `message()`, as it reaches the labels of a `HasLabel` enum. `message_with(&[("count", &3)])` also fills in `:name` placeholders. Labels that macros and pages take as constants, such as a resource's `model_label`, a cluster's `title` or a dashboard's `TITLE`, stay as written.

### Numbers and dates

Each request writes its numbers, amounts of money and dates in one formatting locale, the request's locale unless the panel sets another, whatever the browser's: a `vi` request shows a fee as "2.500.000 ₫", and an `en` one as "₫2,500,000". The renderer passes it to every `Intl.NumberFormat` and `Intl.DateTimeFormat`, in the columns, entries, stats, charts, pickers and notifications. `formatting_locale("vi-VN")` sets a BCP 47 locale apart from the catalog's, for a panel in English whose users read Vietnamese numbers, and `formatting_locale_using(|request, user| ..)` picks one per request; a tag that isn't a language tag, such as `vi_VN`, fails the boot, and one that a resolver returns falls back to the panel's. A column, an entry, a stat or a chart pins a locale of its own with `locale("vi-VN")`, as for figures that their readers know in one country's form, and a currency stays an ISO 4217 code, as `money("VND")` takes it. Dates keep the panel's [time zone](#time-zones).

Number inputs read what users type in the same locale. `TextInput::money("VND")` and the input of a number column take the locale's decimal and grouping separators, so a Vietnamese editor types "2.500.000" and an English one "2,500,000", and both submit the number 2500000, which the server validates as any other; text that the locale can't read is a field error, never a zero (see [Masks, suggestions and copying](fields.md#masks-suggestions-and-copying)). Exports keep numbers and dates as values, so a spreadsheet shows them in its own locale. The Forge writes the writers' fees in each staff member's language, in the posts' fee column, the post form's fee and the Writer fees widget. The application's code reads the request's formatting locale with `halogen::i18n::formatting_locale()`, and its React components with `useFormattingLocale()` from `@halogenhq/react`.

### Right-to-left languages

A catalog whose `layout.direction` is `rtl`, such as an Arabic or Hebrew one, lays the panel out from right to left: `<html dir>` follows the request's locale, the sidebar sits at the inline start, which is then the right edge, menus and popovers align to their trigger's start, the toasts' swipe and the sliders follow the direction, and the arrows and chevrons that point along a line, such as the pagination's and the breadcrumbs', mirror. The renderer styles every side with Tailwind's logical utilities, so a host's component that does the same mirrors with it (see [Custom theme](#custom-theme)).

## Time zones

The panel shows and reads every date and time in its time zone, whatever the browser's zone is. That covers the date and time columns and entries, the pickers of instants, the days that date filters compare, the hours and minutes of a chart's trend, and the timestamps that exports write. `timezone("Asia/Ho_Chi_Minh")` sets the zone by its IANA name. It is UTC, the zone of laravel-rust's clock, unless set, and a name that the zone database lacks fails the boot. `timezone_using(|user| ..)` gives each logged-in user a zone of their own, such as one from their settings. A user without one, or with a name that the database lacks, gets the panel's zone, as guests do. The Forge runs on Hanoi time, and staff who work elsewhere read times in the zone that an admin sets for them on the Staff form.

A picker of an instant reads what the user types as a time in that zone, shows the zone beside its input, and sends the instant in UTC. Its `min_date` and `max_date` are days in that zone. `DateTimePicker::timezone` pins a picker to a zone of its own, as The Forge does to schedule its meetups in Hanoi time wherever their organiser is (see [Dates and times](fields.md#dates-and-times)). A date alone, from a `civil::Date` column, and a wall time, from a `civil::DateTime` column, belong to no zone and read the same everywhere. Exports write instants in ISO 8601 with the zone's offset, as `2026-03-05T03:00:00+07:00`, and a queued export writes in the zone of the request that queued it.

The application's code reads the request's zone with `halogen::i18n::timezone()`. That is how The Forge's Calendar puts each post and meetup on the right day for its user. Its React components read the zone from `useTimeZone()` in `@halogenhq/react`, and hand it to `formatDate` in `@halogenhq/core`, so a moment reads as it does in the panel's own columns (see [React components](plugins.md#react-components)).

## Requests and writes

These options shape how the panel handles its requests, its writes and the files they leave behind.

### Writes

- `database_transactions()` runs each write in a database transaction. The transaction wraps the policy check, the validation, the resource's hooks, the relationship syncs and the `at_dispatch` listeners of its write events, so a failure in any of them rolls the whole write back (see [Resources](resources.md#transactions-and-write-events)). A schema page runs its submit and its header actions in it too, and a record page its submit. A custom page or a dashboard runs its handlers and actions in it through a `transaction` of its own, since Halogen has no database driver to open one for it (see [Handlers](plugins.md#handlers)).
- `resource_create_page_redirect(RedirectPage::Index)` and `resource_edit_page_redirect(..)` choose where every resource's create and edit pages go after a save, the record's edit page unless set, in the panel and under the tenant of the save (see [After a save](resources.md#after-a-save)). A simple resource's modal stays on its list whatever they say.
- `unsaved_changes_alerts()` asks the user to confirm before leaving a create or edit form, or an action's modal, that has unsaved changes, whether through a link, by closing the tab, or by reloading it.

### Middleware and security

- `middleware(..)` adds the application's middleware to every route of the panel, the account pages included. It runs after Halogen's own stack, so it can read the request's CSP nonce. `auth_middleware(..)` adds middleware to the routes of logged-in users, which runs once the panel lets the user in, and on a panel with [guest access](#guest-access) for the guests of its lists and View pages as well. `tenant_middleware(..)` adds middleware to the routes under a [tenant](#tenancy), which runs once `IdentifyTenant` found the tenant, and before the [subscription](#billing) that the panel may require. The Forge uses the first two to have browsers revalidate every page of the panel and never store a logged-in user's page.
- `content_security_policy(|csp| ..)` loosens or tunes the panel's strict Content Security Policy. `csp.add(Directive::ImgSrc, ["https://cdn.example.com"])` lets images load from a CDN of avatars, and `csp.report_to_panel()`, which The Forge calls, logs whatever the policy refuses (see [Security](security.md#content-security-policy)).
- `without_history_encryption()` leaves the pages in the browser's history unencrypted, along with the forms' [drafts](#drafts-and-network-failures). A panel served over plain HTTP needs it (see [Security](security.md#history-encryption)).

### Uploads, exports and imports

- `max_pending_upload_bytes(64 * 1024 * 1024)` caps the bytes of uploads that one user may have waiting for a save (see [Security](security.md#file-uploads-and-rich-editor-attachments)).
- `files_disk("local")` names the private disk for the panel's own files, in place of the default disk: the uploads waiting for a save, and the files of exports and imports. `allow_public_files_disk()` accepts a public disk (see [Security](security.md#exports-and-imports)).
- `exports_retention(2.days())` keeps the files of queued exports and imports for that long rather than a week: the downloads that their notifications link to, and the rows that an import failed on. Once a file is older, its link answers `410` with a page that says the file expired after so many days, and that running the export or the import again makes another. That holds even before the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes it. The span counts days of 24 hours or shorter units. A span that counts months or years, whose length varies, or one that isn't positive, panics as the panel is built. The Forge's mailing service collects a workbook of readers' addresses on the day it is exported, so The Forge keeps the files for two days.

A queued export or import runs under the panel and the tenant of the request that started it, so its rows are the tenant's and its notification's link leads under the tenant (see [Work outside a request](#work-outside-a-request)).

## Realtime

Several people often work on the same records at once: an editor-in-chief and a section editor on one story, a few moderators on one queue. `broadcasting()` keeps their screens in step. Each write that the panel makes reaches the other browsers that show what it changed, and each of them reloads only what it shows, under its own user's query scope and policy.

### Broadcasting

`broadcasting()` broadcasts each write of the panel once it commits: a record created, updated or deleted, and an action run on one record or on a selection. The panel's listeners hear its [write events](resources.md#transactions-and-write-events) and send a `RecordsChanged` through the application's default broadcast connection, which is Reverb's in production (see Laravel for Rust's broadcasting and WebSockets guides). It goes to every browser but the tab that wrote, and carries IDs alone: the panel's path, the resource's slug, the record's key, the key of the user who wrote, and whether the write deleted the record. Each page that shows the record reloads it from the server, so no browser learns a value that its user may not see. Only the panel's own writes broadcast. A record that the application changes elsewhere, such as in a job, shows as each page next loads it.

The channels are private, and the panel authorizes them at `POST {panel}/broadcasting/auth`, behind its own middleware. In a panel with [tenants](#tenancy), each page asks the endpoint of its tenant, `POST {panel}/{tenant}/broadcasting/auth`, on the tenant's host with a tenant domain, which identifies the tenant and checks that the user belongs to it as every request under the tenant does, and the panel's own endpoint authorizes the user's channel alone:

| Channel | Carries | Who may subscribe |
|---|---|---|
| `halogen.{panel}.{resource}` | The writes of the resource's records, for its lists, widgets and badge | A user whom the resource's policy lets `view_any` |
| `halogen.{panel}.{resource}.{key}` | The writes of one record, for its open edit forms, and its discussion's messages | A user who may open the record's View or edit page |
| `presence-halogen.{panel}.{resource}.{key}` | Who has the record's edit form open, and the field each of them is in | The same users as the record's channel |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | The edits of a [collaborative field](#working-together)'s document | A user who may join the document: the policy lets them update the record, and the field is theirs to write |
| `halogen-user.{key}` | The user's broadcast notifications | The user whose key it is |

`{panel}` is the panel's path without its slashes, as `admin`, followed in a panel with tenants by the segment of the tenant, as `admin.forge`, so that a write of The Forge's reaches The Forge's pages alone, and the tenant's endpoint authorizes that tenant's channels alone. `{resource}` is the resource's slug, with a cluster's `/` written `;`. A record whose key holds a character that a channel name can't, such as a space, has no channel of its own, and its edit form isn't live.

When the default connection is Reverb's, each page carries the server's key, host and port, and the panel adds the server's origin to its Content Security Policy's `connect-src`. With any other connection, as with `BROADCAST_CONNECTION=log` in development or in tests, the pages connect to nothing: a list polls its records every 15 seconds, and forms, widgets and badges load with the page. Broadcasts go through the queue, so a worker delivers them; [Deployment](deployment.md#realtime) covers the Reverb server and its settings. A page connects for a user whom the panel lets in, so a guest's list polls.

[`Notification::broadcast(&user)`](actions.md#results-and-notifications) shows a notification as a toast in each page of the panel that the user has open, on the user's channel, and reloads the count of their bell. A page that is closed misses it, so a notification that must wait for the user also goes [to the database](#database-notifications). The Forge tells a writer both ways that an editor published their post.

### Live lists

A resource's list reloads its records, its row actions and its groups on the resource's channel, at most once every two seconds, so a bulk action's burst reloads it once. The rows don't move under the user's pointer: the list counts the changes in a "N updated · Refresh" pill, and Refresh reloads it. A table's `auto_refresh()` reloads it at once instead, for a list whose users work through it together and want each change as it comes. The Forge's moderators see one another's approvals in the comments queue.

### Live record forms

In a panel that broadcasts, a record's edit form shows the others who have it open as avatars at its top, each named by its tooltip, and follows their saves. A save that another user makes reloads the page's record alone, and the form merges it field by field, against the values it held when the reload began:

- A field that the user left alone takes the saved value.
- A field that the user changed keeps the user's value. When the save changed it too, the field's heading names who saved another value, and a banner reads "Minh Nguyen saved this · Review changes". Review changes opens the choice of the value to keep in each such field, the same choice as after a [stale save](resources.md#stale-saves), and Apply puts the chosen values in the form without saving it.
- What the user types while the reload runs stays.

The form takes the record's latest version only when no field conflicts, or once the user has chosen. A save before then still meets the [version check](resources.md#stale-saves) and its dialog, so it never overwrites the other user's value unseen. A record that another user deletes shows a banner that says who deleted it.

Each form also tells the others the field its user is in, and shows on each field the avatars of the others in it, until they leave the field or the page, or for 30 seconds without word. The form sends the field's name and never its value, as a client event over Reverb (`client-focus`), which goes from browser to browser without reaching the application. A field that a policy shows to some users alone (`visible_to`), or that a condition shows or hides (`visible_when`, `hidden_when`), tells nothing, so no one learns of a field that they may not see. Reverb accepts client events from a channel's members unless `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none` turns them off, and the forms then show who is there without the fields they are in.

The Forge's newsroom edits its posts this way. When a section editor saves a post's excerpt while the editor-in-chief retitles it, her form takes the excerpt and keeps her title. The writer's fee, which only some of the staff see, tells no one who is in it. A field that two people write at the same moment, such as a post's article, is a [collaborative field](#working-together) instead, whose edits merge as they are typed.

### Live widgets and badges

A [table widget](#table-widgets) reloads on its resource's channel like the resource's list, keeping its search, sort, filters and page. `live::<Comment>()` among a widget's options does the same for a widget whose data comes from a resource's records, such as a stats overview: it reloads on the channel of the resource whose model is `Comment`, for a user whom that resource's `view_any` allows, and keeps the dashboard's filters. A live widget in a panel that Reverb reaches doesn't poll, and its `poll` takes over where Reverb doesn't, so `poll` stays the way to follow data that comes from no resource.

The navigation's badges reload in the same way, on the channels of the resources whose items have a [navigation badge](resources.md#labels-urls-and-navigation), at most once every two seconds. The Forge's Comments badge and the pending comments on its dashboard follow the moderators as they work.

### Testing realtime

`laravel::broadcast::fake()` records what the panel broadcasts during a test, and `halogen::testing::BroadcastAssertions` asserts on it. `assert_record_broadcast::<PostResource, User>(post.id)` checks that a write broadcast a `RecordsChanged` for the record on its resource's channel and on its own, and `assert_notification_broadcast(&author, "Published")` that a notification reached its user's panels. A test that builds the application with Reverb's settings, as The Forge's realtime tests do, finds each live prop's channel in the page's metadata, and the grant of a presence channel, whose member data is the user's `id`, `name` and `avatarUrl` and nothing else. The focus that the forms send never reaches the server, so browser tests check what goes over the socket. The discussions and the collaborative fields have assertions of their own (see [Testing](testing.md#discussions)).

## Dashboards

A dashboard is a page of [widgets](#widgets) laid out on a grid, inside the panel's layout like any other page. It has an item in the navigation, a policy that decides who opens it, actions in its header, and, when it wants them, a form of filters that its widgets read. A panel has as many dashboards as it needs. Each is a type of the application that implements two traits: `PanelPage`, which names its user model and its slug, and `Dashboard`, which describes the page. `.dashboard::<AdminDashboard>()` registers it. The dashboard whose slug is empty is the panel's [home page](#the-home-page), at the panel's own path, or at each tenant's in a panel with [tenants](#tenancy). Every other lives at `{panel}/{slug}`, under the tenant's path in a panel with tenants.

`halogen:install` writes a home dashboard with neither widgets nor filters into `src/admin/dashboard.rs` and registers it, so every panel starts with a home page. `make:halogen-widget` adds each widget it writes to that dashboard (see [Writing a widget](#writing-a-widget)). The Forge's home dashboard is its editor-in-chief's morning:

```rust,standalone_crate
# use app::*;
use std::time::Duration;

use halogen::form::{DateRangePicker, Form, Select};
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};
use laravel::time::ToSpan;

use crate::admin::dashboard::DashboardFilters;
use crate::admin::widgets::{AudienceOverview, NewSubscribers, PendingComments, PostsByCategory, WriterFees};
use crate::models::{Category, CategoryPolicy, Comment, PostPolicy, SubscriberPolicy, User};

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
            // The morning's figures show with the page, rather than right after it, and the pending comments' count
            // follows the moderators as they work.
            .add_with::<AudienceOverview>(|widget| widget.eager().column_span_full().live::<Comment>())
            .add_with::<WriterFees>(|widget| widget.can_view(PostPolicy::view_fee))
            // Counting the subscribers by day is expensive, and changes slowly.
            .add_with::<NewSubscribers>(|widget| {
                widget.can_view(SubscriberPolicy::view_any).cache(10.minutes(), 1.hour())
            })
            .add::<PostsByCategory>()
            // The queue follows the comments as they arrive and as they are moderated, and polls where no Reverb
            // server reaches the panel.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
    }
}
# fn main() {}
```

`fn widgets` is the only function that a dashboard must write. It lists the widgets in the order they show. `add` takes a widget as it is, and `add_with` sets its options: here, who may see it, whether it arrives with the page, how long its data stays cached, what it reloads on, and how tall it stands while it loads (see [Placement and loading](#placement-and-loading)). A widget listed twice panics as the panel is built. The widgets lay out in two columns, side by side once each keeps 14 rem in the dashboard's width, unless `fn columns()` returns another `Columns`, a bare count such as `3.into()` or a `Responsive` one such as `Responsive::new(1).at(ContainerSize::Xl3, 3).into()` (see [Layouts](fields.md#layouts)). `type Filters` and `fn filters` declare and lay out the [filters](#dashboard-filters). A dashboard without filters declares `type Filters = ()` and leaves `fn filters` out.

A dashboard shows every widget it lists, so the boot fails when one of them is placed on a resource's page with `on`, which only a resource's own widgets take. The boot also fails in these cases:

- the dashboard's slug is already a resource's, a page's, a cluster's or one of the panel's own paths;
- one of its filters' fields or header actions has an empty label;
- two of its header actions share a [key binding](actions.md#key-bindings).

### The home page

The panel's own path, `/admin`, opens its home page, the dashboard whose `SLUG` is empty. It heads the navigation as the "Dashboard" item, in the user's language and with the `DashboardNavigationItem` [icon](#icons). Its heading and browser tab read "Dashboard" unless `const TITLE` names it otherwise. The panel's logo leads to it, as does the link home on an error page. The Forge opens on the home dashboard shown above. In a panel with [tenants](#tenancy), the home page is each tenant's own path, as `/admin/forge`, or its host's, and the panel's path leads there, to the user's default tenant (see [Where a member lands](#where-a-member-lands)).

Some panels' users start their day elsewhere, such as in a list. A panel without a home dashboard sends them there in its place, and the logo and the error pages lead there too, while the navigation has no Dashboard item:

- `home_url_using(|user| ..)` gives the URL for each user, a typed one such as `DraftResource::url_in::<Write>(ResourcePage::Index)`, which follows the request's tenant, so that each tenant's home leads to that tenant's list. The Forge's contributors' portal sends each writer from `/write`, and from a publication's home, as `/write/forge`, to their drafts there, `/write/forge/drafts`.
- `home_url("https://theforge.example")` gives one URL for every user, such as another site's address, which may come from the configuration like the panel's other paths. A path written as text names no tenant, so a panel with tenants leads to one of its own pages through `home_url_using`.

A panel has one or the other: the boot fails when two dashboards have an empty slug, and when a home dashboard and a home URL both claim the path. At the path of a panel with neither, the user finds links to the pages they may open.

### More dashboards

A dashboard with a slug of its own lives at `{panel}/{slug}`, with an item of its own in the navigation, which `Dashboard`'s constants describe:

- `TITLE` is the dashboard's heading and its browser tab's title. Such a dashboard must have one, and the boot fails without it.
- `NAVIGATION_LABEL` labels its item, with the title unless set. `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT` place it as a resource's arguments do. `SHOULD_REGISTER_NAVIGATION = false` keeps it out of the navigation, and its URL goes on working.

`fn authorize(user)` decides who may open the dashboard, usually through a policy method. Without it, everyone the panel admits may. A user whom it refuses sees neither its navigation item nor its entry in the command palette, and its URL answers them `403` with the refusal's message. `fn header_actions` lists the [page actions](actions.md#page-actions) beside its heading, as a schema page's does, with `actions.add::<RemoveBouncedReaders>()`, where the action implements `PageAction<AudienceDashboard>`. Each runs at `POST {panel}/{slug}/actions/{action}`, under the dashboard's `authorize` as well as its own. A dashboard joins no [cluster](#clusters).

The Forge's community team works from a dashboard of its own at `/admin/forge/audience`, the first item of the Audience desk, open to those who may list the readers. It charts the readers who joined each day, lists the comments waiting for a moderator, and keeps its days behind a Filters button in its header. It also offers "Remove bounced readers", which clears out the readers whose address bounced:

```rust,standalone_crate
# use app::*;
use std::time::Duration;

use halogen::form::{DateRangePicker, Form};
use halogen::widgets::{ContainerSize, Widgets};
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
            .add_with::<NewSubscribers>(|widget| widget.cache(10.minutes(), 1.hour()).visible_from(ContainerSize::Lg))
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
    }
}
# fn main() {}
```

### Dashboard filters

A dashboard's filters are a struct that derives `halogen::Input`, like an action's input, and `type Filters` names it. The Forge's two dashboards share one, which narrows their charts to a range of days and, on the home dashboard, to one section of the magazine:

```rust,standalone_crate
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

`fn filters` lays their form out over that struct, as a schema page lays out its own, and the form follows the panel's [form defaults](#form-defaults). The values travel in the query string, as `filters[from]`, so a filtered dashboard is a link to share. On each request, before any widget runs, the fields' rules validate the values and fill in the defaults. Invalid filters show their errors on the form, and the widgets read the defaults instead.

A dashboard lists only widgets whose own `type Filters` is its struct, so the compiler makes sure that each of them reads the filters that the dashboard sets. A widget whose filters are `()` belongs on a dashboard without filters, on a schema page, or on a resource's page. Dashboards that share a struct of filters can share their widgets as well, as The Forge's two dashboards share their chart of subscribers and their queue of pending comments.

A relationship select among the filters offers the records of its related model's resource, under that resource's query scope and policy, and the tenant's, as it does in a resource's form. The Forge's Section lists the current title's categories that the user may see, and a user who may not list them doesn't see the filter at all. The options load from the dashboard's own `{dashboard}/fields/{field}/options`, which also serves a select whose options follow another filter, and the form shows the chosen record's label from the first paint.

Two constants change the form's behavior:

- `SHOULD_PERSIST_FILTERS = true` makes the browser remember the filters that each user applied last, as a list remembers its query, for each tenant in a panel with tenants. A visit without filters in its query string, such as one from the navigation, returns to them. A link that sets filters shows its own, and clearing the filters forgets them. The browser forgets them at logout too.
- `HAS_FILTERS_IN_MODAL = true` puts the form in a modal, behind a Filters button in the dashboard's header that counts the filters in force, rather than above the widgets.

The filters run on no table and reach only the dashboard's widgets. The boot therefore refuses what only a resource's or a schema page's form can do:

- a relationship select whose model has no resource in the panel, or whose related model the builder can't tell;
- a `unique` rule, which needs a table;
- an `after_state_updated`, for which only a resource's create and edit forms send their state;
- a form action that runs on the server.

It also fails when the filters' fields read one another in a cycle.

## Widgets

A widget is a type that implements `Widget`. It shows on a dashboard, above or below a schema page's content, or above or below a resource's pages. Its `Content` is the kind of thing it shows, and its `content` builds that from a `Context`:

- `user()` is the user who sees it;
- `filters()` holds the dashboard's validated filters;
- on a resource's page, `table_query()` is the list's query and `record_key()` the record's key, and `page()` says which page it is;
- `is_panel::<Write>()` says whether it shows in the panel `Write`, for a widget that the dashboards of [several panels](#several-panels) list and that differs by panel.

`HEADING` and `DESCRIPTION` give the widget a title and a line under it. `fn heading(context)` works the heading out instead, for the user and the filters, such as a heading that names the days the widget counts. The Forge's chart of published posts reads "by section", or "by subsection" once a section is chosen. The heading runs with the page, before the content does.

A widget counts only what its user may see. `context.scope::<Post>(Post::query())` narrows a query to the records that the user may list on the posts resource, through that resource's tenant and its `query` function, as the list itself does. It leaves the query of a model with no resource in the panel as it is. Code outside a widget reads the same scope through `PostResource::scoped_query(&user)`. Widgets show to logged-in users alone, so a guest's list and View pages have none.

| Content | Shows |
|---|---|
| `StatsOverviewWidget::new([..])` | Figures side by side (see [Stats](#stats)). |
| `ChartWidget::line()`, `bar()`, `area()`, `pie()`, `doughnut()`, `polar_area()`, `radar()`, `scatter()`, `bubble()` | A chart of values, a trend or a partition (see [Charts](#charts)). |
| `TableWidget::<CommentResource>::new()` | A resource's table, with its record actions if the widget offers them (see [Table widgets](#table-widgets)). |
| A struct that implements `CustomWidget` | A component of the application's asset module, rendered with the struct as its `data` (see [Plugins](plugins.md#custom-fields-columns-and-entries)). |

A widget goes by its name, its type's name in kebab case, such as `pending-comments` for `PendingComments`. The query string keeps the widget's own state under that name.

### Writing a widget

`laravel make:halogen-widget PostsOverview` writes a stats overview into `src/admin/widgets`. `--chart` writes a line chart, and `--table --resource PostResource` a table of that resource's records. `--model Post` starts a stats overview or a chart from a model: the stats count its records with `Stat::count::<Post>()`, and the chart is a trend of the records created on each of the last 30 days, by the model's `created_at` or else its first timestamp. The generator adds the widget to the home dashboard's list in `src/admin/dashboard.rs`, as `halogen:install` wrote it. `--without-dashboard` leaves it out, for a resource's page or another dashboard.

### Placement and loading

The panel authorizes a widget for the user before any of its queries runs. Each widget's data is a page prop of its own, which the page asks for just after it renders, or, for a [chart](#charts), once it scrolls into view. A slow widget therefore holds no other up, and a widget that fails shows its error in its own place while the rest of the page renders. `add_with` sets a widget's options:

| Option | Does |
|---|---|
| `can_view(PostPolicy::view_fee)` | Shows the widget only to users whom the policy method allows. Anyone else neither sees it nor receives its data, and its content never runs for them. Each reload of its data checks again. |
| `eager()` | Sends its data with the page itself instead of right after it. |
| `poll(Duration::from_secs(30))` | Reloads its data at that interval for as long as the page stays open, pausing while a save is in flight. A live widget polls only where no Reverb server reaches the panel. |
| `live::<Comment>()` | Reloads its data as the records of the model's resource change, in a panel that [broadcasts](#live-widgets-and-badges). A table widget is live without it. |
| `cache(10.minutes(), 1.hour())` | Caches its data: fresh for the first span, and after that, until the second, shown while it is computed again in the background. The cache key holds the widget, the filters, the table query or record, the user, and the tenant in a panel with tenants. |
| `column_span(2)`, `column_span_full()` | How many of the grid's columns it covers. A stats overview and a table cover them all unless set, and a chart or a custom widget one. |
| `visible_from(ContainerSize::Lg)` | Shows the widget once the dashboard's grid is that wide, 32 rem for `Lg`, so a narrower grid, such as a phone's, leaves it out. `ContainerSize` is in `halogen::widgets`. |
| `placeholder_height(320)` | Holds its place at that many pixels while its data loads, instead of at its kind's height, so the page doesn't shift when the data arrives. |
| `on(WidgetPage::Index)` | Shows a resource's widget on that page alone (see below). |

A resource's pages hold widgets too. `header_widgets` lists those above its list and record pages, and `footer_widgets` those below (see [Widgets on a resource's pages](resources.md#widgets-on-a-resources-pages)). Each shows on the list and on every record's edit and View pages, unless `on(WidgetPage::Index)`, `on(WidgetPage::Edit)` or `on(WidgetPage::View)` places it, once for each page that shows it. The other pages neither show the widget, nor compute its data, nor load its code. On the list, the widget reads the table's query, and on a record's page, the record's key. A widget in both the header and the footer of a page that shows both fails the boot. The Forge's posts list opens with the posts published each week, which a post's own pages leave out. Its subscribers list opens with the audience's growth, and only a venue's View page shows the meetups the venue has held.

A [schema page](#header-actions-and-widgets) holds widgets above and below its content in the same way.

### Stats

A stats overview lines its figures up side by side. Each is a `Stat` with a label and a value: a number, which the renderer writes in the panel's locale, or a text.

- `Stat::new("Uptime", "99.9%")` takes a value that the application worked out.
- `Stat::count::<Post>()` counts the model's records, under the model's plural name as the resource's navigation item has it, "Subscribers" for `Subscriber`.
- `Stat::sum(Post::fee)`, `avg`, `min` and `max` aggregate a numeric column under the column's name, and a sum of no records is `0`.

`query(..)` aggregates the records of a query rather than all of the model's, `label(..)` names the figure differently, and awaiting the stat runs the query. A stat of a tenant-owned model counts the current tenant's records when its query comes from `context.scope`. Each stat then takes these options:

- `icon(Icon::Users)` puts an icon next to its label.
- `url(..)` makes the whole card a link to the records it counts. `ListUrl::<CommentResource>::new().tab("pending").url()?` builds the URL of a resource's list, typed by the resource, opening on a tab, and with `filter(Comment::status, ..)` or `filter_named("mine", true)` set.
- `description` and `description_icon` put a line under the value, and `chart([..])` draws a sparkline of its trend, such as a `Trend`'s values.
- `color` colors the description and the sparkline, and `description_color` and `chart_color` color one of them on its own.
- `money("VND")` writes the value as an amount in that currency, an ISO 4217 code, in the panel's locale. A code that isn't three letters panics.
- `compare_previous(Subscriber::created_at, 30)` aggregates the records dated by that column within the last 30 days, does the same for the 30 days before them, and shows the change under the value, as "+12% vs the previous 30 days". A rise shows in the success color and a fall in the danger color. With nothing to compare against, such as no records in the earlier days, the stat shows no change.

The Forge's morning figures show an editor how the audience grew, and take a moderator to the moderation queue's Pending tab:

```rust,standalone_crate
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

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let subscribed = || {
            context
                .scope::<Subscriber>(Subscriber::query())
                .filter(Subscriber::status.eq(SubscriberStatus::Subscribed))
        };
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
                .query(
                    context
                        .scope::<Comment>(Comment::query())
                        .filter(Comment::status.eq(CommentStatus::Pending)),
                )
                .label("Pending comments")
                .await?
                .icon(Icon::MessageSquare)
                .url(ListUrl::<CommentResource>::new().tab("pending").url()?),
        ]))
    }
}
# fn main() {}
```

An overview without stats shows its `empty_state` in their place: `EmptyState::new("No meetups held yet")` with a `description`, an `icon` and an `action("Plan a meetup", url)`, a link to the page that the data comes from. The Forge's venue page shows one until the venue has held a meetup, with the link for those who may plan one. Without an empty state, an overview with no stats shows nothing.

Stats compute their own figures, so a figure may come from any query, as The Forge's writer fees do:

```rust,standalone_crate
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

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let month = today().first_of_month().at(0, 0, 0, 0).in_tz("UTC")?.timestamp();
        let published = || {
            context
                .scope::<Post>(Post::query())
                .filter(Post::published.eq(true))
                .filter(Post::published_at.ge(month))
        };
        Ok(StatsOverviewWidget::new([
            Stat::sum(Post::fee).query(published()).label("Fees").await?.money("VND").color(Color::Warning),
            Stat::max(Post::fee).query(published()).label("Highest fee").await?.money("VND"),
        ]))
    }
}
# fn main() {}
```

### Charts

How a chart draws its datasets depends on its kind:

- A line, bar or area chart draws each dataset's values along the chart's `labels`, a value for each label.
- A pie, doughnut or polar area chart draws its first dataset as slices. A polar area's slices share the circle equally, and each reaches as far out as its value.
- A radar chart draws each dataset's values around a center, a spoke for each label.
- A scatter chart draws the points of `Dataset::points("Talks", [(20.0, 40.0)])`, and a bubble chart those of `Dataset::bubbles("Talks", [(20.0, 40.0, 3.0)])`, each as large as its third value.

`labels([..])` sets the chart's labels, and `dataset(Dataset::new("Posts", [3.0, 5.0]))` adds a dataset's values. A trend or a partition gives both at once. `color(Color::Info)` gives a dataset its color. The datasets without one take the colors of the panel's chart palette in turn, each with a contrast of 3:1 against a card in light and in dark mode. Under the drawing, "Show the data" opens the chart's values as a table. Assistive technology reads that table, since the drawing is hidden from it.

A chart asks for its data once it scrolls into view rather than right after the page renders, and its code loads along with the data. A chart below the fold costs neither a query nor a download until the user reaches it. An `eager()` chart comes with the page.

#### Trends

A trend aggregates a model's records for each bucket of a date column. `Trend::count(query, Post::published_at)` counts them, and `sum`, `avg`, `min` and `max` take the column to aggregate after the date. `per(..)` sets the bucket, `Interval::Minute`, `Hour`, `Day`, `Week`, `Month` or `Year`, a day unless set. `last(8)` covers the last eight buckets, the current one included, and `between(from, to)` the buckets of the rows dated from one day through the other. Without either, a trend covers the last 30. Each bucket in the range has a value, `0` when it holds no records, so the chart's labels are evenly spaced.

The buckets follow the date column's time in UTC, as laravel-rust stores it, and a trend reads the same on PostgreSQL, MySQL, MariaDB and SQLite. Weeks start on Monday, as in ISO 8601, unless `week_starts_on(Weekday::Sunday)` names another day.

`chart.trend("Posts", &weeks)` adds a trend's values as a dataset and its buckets as the chart's labels. The renderer writes each bucket in the page's locale:

- a day or a week by its first day, as "Nov 30", a month as "Dec 2026" and a year as "2026", in UTC like the bucket;
- an hour or a minute in the user's [time zone](#time-zones).

The bucket still under way, such as the current week, shows as a lighter bar or a hollow point, and as "Nov 30, 2026 (so far)" in the table, so that a week cut short doesn't look like a drop. `stacked()` stacks several trends over one range, as The Forge's posts list does with the posts that each section published each week:

```rust,standalone_crate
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
        let sections = context
            .scope::<Category>(Category::query())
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

A partition aggregates a model's records for each related record, in a single `GROUP BY` that joins the related model for the groups' labels: `Partition::count(posts, Post::category_id).labels(Category::name).await?`. It groups by a foreign key, the column that a relationship select writes. `labels` takes a text column of the model whose key that column holds, so a label from any other model fails to compile. The groups come in their labels' order, and a record with no related record is left out. `sum`, `avg`, `min` and `max` take the column to aggregate after the foreign key, and `chart.partition("Posts", &sections)` adds the groups as a dataset under their labels. The Forge's home dashboard counts the published posts of each section, or of each subsection once its Section filter names one:

```rust,standalone_crate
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

- `stacked()` stacks the datasets' values on one another, as parts of a whole.
- `horizontal()` lays a bar chart on its side, with the labels down the side.
- `y_axis(format)` writes the numbers of the value axis, and the values in the tooltip and the table, with a `halogen::schema::NumberFormat`, such as an amount of money in a currency or in its short form.
- `max_height(240)` keeps the drawing from growing taller than that many pixels.
- `collapsible()` lets the viewer fold the drawing under the chart's heading and unfold it again.
- `curve(Curve::Smooth)` joins a line's or an area's values with a curve, and `Curve::Step` with steps. Values join with straight lines unless set, which suits counts, since a curve suggests values in between that never happened.
- `empty_state(EmptyState::new(..))` shows in place of a chart without values, as a stats overview's does. Without one, the chart says that it has no data to show.

#### A chart's filter

A chart can offer a choice above its drawing, such as how far back it goes. The choices are a type of the application: an enum that derives `HasLabel` and `HasOptions` and has a `Default`. `context.chart_filter::<Period>()` reads the option that the viewer picked, or the default when they picked none or one that the type lacks. `filter(&period)` offers the options with that one picked. The query string carries the pick under the widget's name, as `growth[filter]=yearly` for the chart below. Picking another option reloads that chart alone, once any save in flight has finished:

```rust,standalone_crate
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
        let subscribers = Trend::count(context.scope::<Subscriber>(Subscriber::query()), Subscriber::created_at);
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

`TableWidget::<CommentResource>::new()` shows a resource's table under the resource's `view_any`, so only a user who may list the records sees it, narrowed to the records of the resource's scope for that user and the current tenant. The table is the resource's own, with its columns, search, sort, filters and pagination, under the widget's heading. The list's header and toolbar actions stay on the list, and so does its Views menu of [saved views](#saved-views).

The widget pages as the resource's list does: by numbered pages, or, for a list that [pages by cursor](columns.md#pages-without-a-count) or scrolls infinitely, by cursor with previous and next, since a widget never scrolls on its own. The table keeps its search, sort, filters and page in the query string under the widget's name, as `pending-comments[cursor]=..` or `latest-posts[page]=2`. That keeps them apart from the page's own table and from other widgets' tables, and a change to any of them reloads that widget alone. In a panel that broadcasts, the widget also reloads as the resource's records change, keeping all four (see [Live widgets and badges](#live-widgets-and-badges)).

The widget's content sets what a query string that sets nothing reads, and narrows the table:

- `columns((Comment::body, Comment::created_at))` shows those columns of the table alone, in that order. A column that the table hides from the user stays hidden.
- `query(|query| query.filter(..))` narrows the records inside the resource's scope, and the table's search, filters and sort work within what it keeps. The closure captures whatever it reads of the widget's context.
- `filter(TAB, "pending")` sets one of the table's filters, or its tab, as long as the query string sets none of the table's filters. `default_sort(Comment::created_at, SortDirection::Desc)` sorts the table.
- `per_page(10)` shows pages of that size, which must be one that the resource's table offers.
- `limit(5)` shows the first five records of the sort without a pager, and `without_pagination()` the first page at the table's size, without a pager.
- `with_actions()` offers the table's record actions on each row. They run, and are authorized, as on the resource's list, and their modals open over the dashboard.

The Forge's moderators approve comments from the dashboard as they do from the moderation queue. The queue scrolls, so they page through the widget's comments by cursor:

```rust,standalone_crate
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

Some pages edit no resource's records. A schema page belongs to no resource, and Rust lays it out with the fields, entries and layouts of a resource's form, over data that the application loads and saves itself. The Forge's Settings page edits the magazine's settings. `#[halogen::page]` turns an `impl` block with a `components` function into a page, and `.page::<SettingsPage>()` registers it:

```rust,standalone_crate
# use app::*;
use halogen::form::{CodeEditor, Form, Language, Section, TextInput, Toggle};
use halogen::{ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::navigation::WebsiteCluster;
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

#[halogen::page(policy = AdminPolicy::view_settings, navigation_icon = Icon::Settings, cluster = WebsiteCluster)]
impl SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form.components((
            Section::new("Publication").aside().schema((
                TextInput::new(Settings::site_name).required().max_length(100),
                TextInput::new(Settings::tagline).max_length(255),
                TextInput::new(Settings::contact_email).email().required(),
                Toggle::new(Settings::comments_enabled_by_default).label("Open new posts for comments"),
            )),
            Section::new("Search engines").aside().schema((CodeEditor::new(Settings::structured_data)
                .label("Structured data")
                .language(Language::Json),)),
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

    /// Everyone on the staff reads the settings, and editors change them.
    fn authorize_submit(user: &User) -> Access {
        match AdminPolicy::update_settings(user) {
            true => Access::allow(),
            false => Access::deny("Only editors change the settings."),
        }
    }

    async fn submit(_user: &User, settings: Settings) -> laravel::Result<ActionResult> {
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

The page lives at `{panel}/{slug}`, or under its [cluster's](#clusters) path, here `{panel}/website/settings`, and under the current tenant in a panel with [tenants](#tenancy). `SettingsPage::url()` gives that URL in the panel `Admin`, following the panel's path and the request's tenant, for a navigation item's `url_using` or a notification's link, and `SettingsPage::url_in::<Write>()` its URL in another panel that registers it (see [Pages in several panels](#pages-in-several-panels)). The navigation shows the page to the users whom its policy method allows, here in the Website cluster's sub-navigation, and anyone else who opens it gets a `403`.

The `impl` block defines `components` and any of the other functions:

| Function | What it does | Without it |
|---|---|---|
| `components(form)` | Lays the form out over the page's data: a struct that derives `halogen::Input`, or `()` for a page without data. It isn't `async`. | Required. |
| `mount(user)` | Loads the data that the form opens with. It may be `async`. | The form opens on its fields' defaults. |
| `submit(user, data)` | Receives the data once it passes the fields' rules, with the value from `mount` in each field that the user may not change. It may be `async`, and returns an [`ActionResult`](actions.md#results-and-notifications). | The form is read-only. |
| `authorize_submit(user)` | Decides who of the users that may open the page may also submit it (see [Who may submit](#who-may-submit)). | Everyone who may open the page. |
| `title(user, data)`, `subheading(user, data)` | Word the page's heading and the line under it, for the user and the data that `mount` gave, such as a heading that names the user's own team. | The macro's `title`, and no subheading. |
| `header_actions(actions)` | Lists the actions beside the heading (see [Header actions and widgets](#header-actions-and-widgets)). | No actions. |
| `header_widgets(widgets)`, `footer_widgets(widgets)` | List the widgets above and below the content. | No widgets. |
| `table()` | Puts a table under the form (see [A table under the form](#a-table-under-the-form)). | No table. |
| `navigation_badge(user)` | Gives the page's navigation item a badge. It may be `async`. | No badge. |

`submit`'s result decides what follows. `ActionResult::none()` stays on the page with the toast "Saved.", a result with a toast of its own shows that toast instead, and a result with a `redirect` goes there. A client error, such as `laravel::abort_with(409, "..")`, shows its message in a danger toast and keeps what the user typed. A page with a `submit` may hold [form actions](actions.md#form-actions) in its form, such as The Forge's "Send a test email" beside the contact address. In a panel with tenants, `mount` and `submit` read the current tenant with `halogen::tenancy::key`, as the tenant's profile page does.

The macro requires `policy`, a policy method that reads the user and no record. It also takes these arguments:

- `user`, the panel's user model, `crate::models::User` unless given;
- `slug` and `title`, from the type's name without `Page` unless given, and `navigation_label`, the title unless given;
- `navigation_icon`, `navigation_group`, `navigation_sort`, and `navigation = false`, which leaves the page out of the navigation;
- `max_content_width`, the page's content width (see [Layout](#layout));
- `cluster`, the [cluster](#clusters) that the page joins;
- `discussions`, which gives the page a [discussion](#working-together) of its own, one thread for each tenant in a panel with tenants;
- `requires_tenant_subscription = true` or `= false`, which needs the tenant's subscription before the page opens, or keeps the page open under a panel that requires one (see [Billing](#billing)).

A panel that registers the page with `page_with` gives it another slug, label, group, sort or badge in that panel alone, and its functions run the same in each, where `halogen::is_panel` tells them apart (see [Several panels](#several-panels)). With the panel's [`database_transactions()`](#writes), `submit` and the page's actions run in a database transaction, so an error in any of them rolls back every query that it ran.

A schema page needs no frontend code from the application, so it renders alike under every renderer. The same macro declares a [record page](resources.md#record-pages), a form of one record beside its edit page, with `resource = PostResource, record`, and the pages that [register a tenant and edit its profile](#registering-a-tenant-and-its-profile). A page that a form can't express, such as The Forge's month calendar of posts and meetups, is a [custom page](plugins.md#custom-pages), whose content a component of the renderer or a custom element draws. Pages are for the panel's users, so a guest of a panel with guest access is sent to log in.

### Who may submit

`authorize_submit` returns a `bool` or an `Access`, or a `laravel::Result` of either, as a policy method does. A user whom it denies sees the same page and the same data, with the form read-only and without its submit button, under an alert that gives the denial's message. A submit that such a user sends anyway, outside the form, gets a `403` with that message, and `submit` never runs for them.

The Forge's Settings page is open to the whole staff, since anyone may need the magazine's contact address or its tagline. Viewers and authors read it under "Only editors change the settings.", and editors and admins save it.

### Header actions and widgets

`header_actions` lists the [page actions](actions.md#page-actions) beside the page's heading. These are the typed actions that a dashboard's header and a [custom page's](plugins.md#header-actions) take as well, and the layout draws them in the same header. `PageActionGroup` gathers several of them into one menu, with a `label`, an `icon` and the trigger's look, such as `button()` and `outlined()`. A group shows the actions that the user may see, and goes away when none is left. `actions.add_with::<A>(|definition| ..)` adjusts an action's definition where the page lists it, and `actions.in_panel::<Write>(|actions| ..)` lists actions that show and run in one panel alone, for a page that several panels register (see [Several panels](actions.md#several-panels)).

The Forge's Settings page keeps the upkeep of the website and its staff in one outlined "Tools" button, `actions.group(PageActionGroup::new().label("Tools").icon(Icon::Wrench).button().outlined().add::<InviteStaff>().add::<PurgeCache>())`, since the editors reach for it less often than for the form. Inviting staff asks the editor to [confirm it's them](#password-confirmation) first. Viewers see neither tool, so the menu leaves their header empty.

`header_widgets` and `footer_widgets` add [widgets](#widgets) above and below the page's content, built on `widgets` as a dashboard's are, such as `widgets.add::<NextMeetup>()`. Their filters are `()`. Each widget shows to the users whom its `can_view` lets see it, and loads after the page, as a dashboard's do. A widget appears once on a page, so the boot refuses a page that shows the same widget in both places.

### A table under the form

`table()` returns a `PageTable`, a table under the page's form, which the page builds for each request. It holds one of two things:

- `PageTable::resource(TableWidget::<CommentResource>::new().limit(10))` shows a resource's records in the resource's own table, narrowed as a [table widget](#table-widgets) narrows them. The table needs a user whom the resource's policy lets list the records: for any other user, the whole page answers `403`. Give such a page a policy that admits no one beyond the resource's `view_any`.
- `PageTable::source(source, table)` shows the rows of a [`TableSource`](columns.md#tables-from-other-sources), such as a report that a search engine's API returns, in a `Table` of its `#[derive(halogen::Row)]` rows. Its rows have no record pages and no row actions. The table pages by number when the source counts its rows, and by previous and next otherwise.

The boot refuses a source's table that sorts, searches or filters in a way that the source doesn't. Every sort ends with the row's key, so it also refuses a source that sorts but not by the key, and a paged table whose source doesn't sort by the key, which keeps each row on one page.

The table keeps its search, sort, filters and page in the query string under `table`, as `table[page]=2`, apart from the page's form, and a change to any of them reloads the table alone.

### Generating a page

`laravel make:halogen-page Settings` writes a schema page in `src/admin/pages/settings.rs`, adds it to the panel, and writes its test in `tests/settings_page.rs`, which opens the page. `--panel Write` writes it for the panel of that ID type instead: into its module, as `src/write/pages/guidelines.rs`, registered on that panel right after its `id`, with a test that reaches it through `app.halogen().panel::<Write>()`, and for a custom page, with the asset module that loads its component on that panel. Its other flags write other kinds:

- `--form` writes a page that edits its data: the data struct with a field, the form with a `TextInput`, `mount` and `submit`, and a test that opens the form and saves it;
- `--read-only` writes a page that shows its data: the data struct, an entry that shows it, and `mount`, with no `submit`, and the test that opens it;
- `--profile` writes the user's [profile](#authentication-pages) page, with no test;
- `--registration` writes a [sign-up page](#registration), with no test;
- `--tenant-registration` and `--tenant-profile` write the pages that [register a tenant and edit its profile](#registering-a-tenant-and-its-profile), for the tenant model that `--model` names or the page's name holds, the profile at the model's name in kebab case, beside the user's own, with no test;
- `--custom` writes a [custom page](plugins.md#generating-the-pieces) and its component instead, with no test.

## Database notifications

Database notifications are messages that wait for a user until they read them, such as the news that an editor published their post. `database_notifications::<DatabaseNotification>()` keeps them in a table of the application, and puts a bell with the unread count in the bar above the page. `laravel halogen:install --notifications` writes the model, marked `#[halogen::database_notification]`, and the migration of its table. `send_to_database` then delivers any [notification](actions.md#results-and-notifications) to a user:

```rust,standalone_crate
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

The bell opens a drawer of the user's notifications, the newest first, which loads 20 at a time as the user scrolls. There, users mark each notification read or unread, or remove it, and mark them all read or clear them all. Under `sm`, the drawer spans the screen's width, and a long word, such as a URL in a title, breaks rather than widening it.

A notification's actions work in the drawer as they do in a toast. A link opens its URL, and `NotificationAction::run` runs a record action through that action's own endpoint, policy and throttle (see [Results and notifications](actions.md#results-and-notifications)). `mark_as_read()` and `mark_as_unread()` mark the notification before they open the URL or send the run, so leaving the page can't cut the mark short. A link that opens in another tab goes straight away. Choosing a link closes the drawer, as does a run whose action says `close()`.

A notification belongs to its user, not to a tenant: the bell shows the same notifications under every tenant, and a link that leads under one, such as the post's URL above when the publishing request was under The Forge, opens that tenant's page. A notification sent inside a write's transaction is stored only when the write commits. Queued exports and imports tell their user that they finished in the same way, with a link to the file, which works for the panel's [exports retention](#uploads-exports-and-imports), and the [discussions](#working-together) tell the users whom a message mentions. [Testing](testing.md#database-notifications) shows how a test asserts on the notifications it sends.

The bell refreshes its count every 30 seconds. `database_notifications_polling_interval` sets another interval, and `without_database_notifications_polling()` refreshes the count only as pages load. In a panel that [broadcasts](#broadcasting), a notification sent with `broadcast` as well refreshes it at once. A store that fails to count, as when its table is missing, goes to Laravel for Rust's error reporting, and the pages render without the bell rather than failing. [`halogen:doctor`](deployment.md#checking-a-release) names the missing table.

`database_notifications_position(DatabaseNotificationsPosition::Sidebar)` moves the bell from the bar above the page into the sidebar, above the user menu, with the unread count beside it. A narrowed sidebar shows the bell alone, whose label still gives the count. The bell stays in the bar when the navigation is in the bar or left out, and sits in the sidebar of a panel without the bar. The application's own components open the drawer as the bell does, with `openDatabaseNotifications()` from `@halogenhq/core`, such as from a widget that says something waits there.

## Saved views

A saved view is a state of a resource's list that a user keeps under a name and comes back to from the list's Views menu, such as a moderator's "My spam sweep" of the comments or an editor's "This week's tutorials" of the posts. `saved_views::<SavedView>()` keeps the views in a table of the application, and gives every list of the panel a Views menu beside its column manager. `laravel halogen:install --saved-views` writes the model and the migration of its table.

The model is marked `#[halogen::saved_view(user = User)]`, which implements `halogen::SavedViewStore` for it: typed queries of one list's views, each filtered by the user's key, or, for the views that a user may apply, by the view's sharing. The table holds these columns, with an index on the panel, the resource and the user:

- a ULID key;
- the user's key, under a foreign key that cascades on delete;
- the `panel`, which names the lists that the views belong to: the panel's path, as `/admin`, and in a panel with [tenants](#tenancy) the path and the tenant's key, as `/admin/1`;
- the resource's slug;
- the view's name and its state as JSON;
- whether it is shared, and whether it is the user's default;
- the timestamps.

A panel with tenants keeps each tenant's views apart, since a view names the tenant's own records, such as a category of its own: The Forge's editors share "This week's tutorials" over a section of The Forge, and The Anvil's posts list never offers it. The tenant's key, rather than its slug, holds a view to its tenant when the slug changes.

A view keeps everything that the list's URL holds apart from the page: its search, column searches, filters, sort, group, tab and page size. It also keeps the [layout](columns.md#the-viewers-layout) of the table's columns: their visibility, order, pins and widths, and the rows' density. Applying a view writes its query to the URL, as every change of the list does, so the address still shows what the list holds and a link to it opens the same list. A view's state passes through the table's whitelist as it is saved, and again each time it is applied. A view that names a filter, a column, a sort, a group or a tab that the table doesn't have applies without it. A view none of whose filters the table has still keeps the table's default filters off.

The menu lists the user's own views first, and then those that colleagues share, each in name order, and marks the view that the list shows. From it, a user saves the list as a view, saves the list into one of their own views, renames, deletes, shares or stops sharing one, and makes it their default or stops. A view that someone else shares, the user applies, or saves a copy of, which is theirs. Every change is filtered by the user's key, so a change to another user's view, shared or not, answers `404`. The menu loads in a chunk of its own with the first list that shows it. Each change waits until no other request is in flight, so that another response doesn't swallow its toast. A guest has no views, so their lists show no menu.

A user has at most one default view of a list, and marking another replaces it. A visit to the list without a query, from the navigation, the command palette or a bookmark of the bare list, goes to the default view's query, ahead of the query that the browser remembers. The list's own visits stay where they are, such as when the user clears its search, so a list whose query the user clears stays cleared.

Sharing a view takes the resource's policy's `share_views`, which the policy may leave out. Without it, nobody shares a view of the list. With it, the users whom both `view_any` and `share_views` allow share theirs with every user of the panel, under the same tenant in a panel with tenants. At The Forge, editors share their views of the posts with the newsroom:

```rust,standalone_crate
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

A list that nobody returns to in the same state, or whose searches are private in themselves, calls `.without_saved_views()` on its table. It shows no Views menu, and its views' endpoints answer `404`. The Forge's staff look subscribers up by their email addresses, which no view should keep. The endpoints are `POST {panel}/{resource}/saved-views` to save a view, and `PATCH` and `DELETE {panel}/{resource}/saved-views/{id}` to change and delete one, under the tenant's path in a panel with tenants, all behind the list's own `view_any`. [`halogen:doctor`](deployment.md#checking-a-release) names a missing table, and [Testing](testing.md#saved-views) shows how a test saves, changes and applies views.

## Working together

Three of the panel's stores keep what its users share beyond the records themselves: the log of who changed what, the discussions beside the records, and the drafts of the fields that several people write at once. Each lives in a table of the application, whose model a macro of Halogen's implements the store for and `halogen:install` writes, since `halogen` itself has no database driver, and each is one call on the panel.

- **The activity log.** `activity_log::<ActivityEntry>()` records every write and action of the panel, with the fields it changed, beside the logins, logouts, impersonations, password resets, denials, exports and imports of the [security events](security.md#security-events), each entry of a write in the write's own transaction. A record's View page shows its timeline to the users whom its policy's `view_activity`, or else its `view`, allows. `activity_log_page(AdminPolicy::view_activity)` lists the whole log at `{panel}/activity`, with an item in the navigation, and `activity_log_retention(1.year())` keeps it for that long, which the scheduled `halogen:prune` holds to. In a panel with tenants, each entry records its tenant, and the Activity page keeps the entries of a deleted record to the tenant they were written under. [Activity log](activity-log.md) covers the model, the timeline and the page.
- **Discussions.** `discussions::<DiscussionMessage>()` keeps the discussions of the resources and pages that ask for one with `discussions` in `#[halogen::resource]` or `#[halogen::page]`: the people who may read a record talk about it in a side sheet of its pages, with replies one level deep and mentions that notify only those who may read it, through the panel's database notifications, which come first. `discussion_mail([DiscussionReason::Mention])` mails the notifications of those reasons too, as each is delivered, through the application's mailer, to the address that the user model converts into. Each panel delivers its own discussions' notifications. In a panel with tenants, a page's discussion is one thread for each tenant, and a notification reaches only a user who still belongs to the tenant that the message was posted under, leading under it. In a panel that broadcasts, each message reloads the discussion in the other browsers on the record's pages. [Discussions](discussions.md) covers who reads and who writes, the mentions and the mail.
- **Collaborative fields.** `collaboration_drafts::<CollaborationDraft>()` keeps the drafts of the [collaborative](fields.md#writing-together) rich editors, whose document every browser that has the record's form open edits at once, the edits merging as they are typed, with each writer's caret in the others' editors. The draft reaches the record only when someone saves, and `collaboration_draft_retention(7.days())` sets how long a draft that nobody edits waits for its save, 30 days unless set, before `halogen:prune` deletes it. The panel fails to boot with a collaborative field and no drafts.

The Forge keeps all three: a year of its newsroom's activity, the review threads of its posts and the planning threads of its newsletter issues, whose mentions reach the editors by email as well, and the article of a post in review, which its writer and its editor write together.

## Reference

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Makes the panel `Admin`, which admits the users whom the policy method allows (see [Introduction](#introduction)). |
| `id::<Write>()` | Names the panel by the ID type `Write`, right after `Panel::new` (see [Several panels](#several-panels)). |
| `path("/backoffice")` | Mounts the panel at another path than `/admin`. |
| `domain("write.example.com")` | Mounts the panel on a host (see [Domains](#domains)). |
| `tenant::<Publication>()`, `tenant_slug_attribute`, `tenant_route_prefix`, `tenant_middleware` | Serves the panel's pages under each of its [tenants](#tenancy), found by their route key or slug. |
| `tenant_domain("{tenant}.example.com")` | Answers each tenant on a [host of its own](#tenant-domains). |
| `tenant_menu_items`, `without_tenant_switcher`, `without_tenant_menu` | The [tenant menu](#the-tenant-menu). |
| `tenant_registration::<RegisterPublicationPage>()`, `tenant_profile::<EditPublicationProfilePage>()` | The pages that [register a tenant and edit its profile](#registering-a-tenant-and-its-profile). |
| `tenant_billing_provider(provider)`, `tenant_billing_route_slug`, `requires_tenant_subscription` | The tenants' [billing](#billing), and the subscription that their pages and writes need. |
| `renderer::<React>()` | Chooses the [renderer](#the-renderer) that draws the panel, which every panel needs. |
| `login`, `without_login`, `login_rate_limit`, `password_reset`, `password_reset_pages`, `email_verification`, `profile` | [Authentication pages](#authentication-pages). |
| `registration::<Register>()` | Lets guests [sign up](#registration). |
| `email_change_verification` | Changes a user's address once its owner [opens the link](#email-change-verification) mailed to it. |
| `social_login([Provider::github()])` | Logs users in through [providers](#social-login). |
| `multi_factor_authentication` | Asks for a [second factor](#multi-factor-authentication). |
| `password_confirmation(15.minutes())` | How long a user's [confirmation that it's them](#password-confirmation) lasts. |
| `impersonation` | Lets the users whom the model allows [act as others](#impersonation). |
| `guest_access` | Opens the lists and View pages that policies allow [to guests](#guest-access). |
| `login_route_slug`, `registration_route_slug`, `request_password_reset_route_slug`, `reset_password_route_slug`, `without_revealable_passwords` | The [paths and passwords](#paths-and-passwords) of the account pages. |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `brand_logo_collapsed`, `favicon`, `touch_icon`, `theme_color`, `manifest` | [Branding](#branding-and-theme). |
| `colors`, `font`, `mono_font`, `serif_font`, `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode` | The [theme](#branding-and-theme): brand colors, fonts, and light and dark mode. |
| `density` | The [density](#density) of the panel's controls, rows and sections. |
| `theme` | Loads the application's [custom theme](#custom-theme) in place of the renderer's stylesheet. |
| `icons` | Replaces the panel's own [icons](#icons). |
| `navigation_groups`, `navigation_item`, `sidebar` | The [sidebar](#the-sidebar), its [links and badges](#links-and-badges), and [items under items](#items-under-items). |
| `sub_navigation_position` | Where every [sub-navigation](#sub-navigation) shows beside its pages. |
| `top_navigation`, `without_topbar`, `without_navigation`, `navigation_using` | Where the [navigation](#navigation) shows, and the [navigation of each user](#the-navigation-of-each-user). |
| `user_menu_items`, `user_menu_position`, `without_user_menu`, `user_name`, `user_avatar` | The [user menu](#the-user-menu). |
| `max_content_width`, `simple_page_max_content_width` | The [layout](#layout). |
| `global_search_key_bindings`, `global_search_debounce`, `without_global_search` | The [command palette](#command-palette). |
| `notifications_position`, `error_notification`, `without_error_notifications`, `without_breadcrumbs` | [Toasts](#toasts) and [breadcrumbs](#breadcrumbs). |
| `form_defaults` | The [defaults](#form-defaults) of every form's fields: seconds, trimming and live validation. |
| `translations`, `locale`, `locale_using`, `catalog` | [Languages](#languages). |
| `timezone`, `timezone_using` | [Time zones](#time-zones). |
| `database_transactions`, `resource_create_page_redirect`, `resource_edit_page_redirect`, `unsaved_changes_alerts` | [Writes](#writes). |
| `middleware`, `auth_middleware`, `content_security_policy`, `without_history_encryption` | [Middleware and security](#middleware-and-security). |
| `max_pending_upload_bytes`, `files_disk`, `allow_public_files_disk`, `exports_retention` | [Uploads, exports and imports](#uploads-exports-and-imports). |
| `broadcasting` | Broadcasts the panel's writes, for [live](#realtime) lists, record forms with presence, widgets and badges, and broadcast notifications. |
| `dashboard::<AdminDashboard>()` | Adds a [dashboard](#dashboards) and its [widgets](#widgets), the home page when its slug is empty. |
| `home_url_using(\|user\| ..)`, `home_url` | Sends the panel's path, a tenant's home and the logo to a URL, typed for each user or one for all, for a panel without a home dashboard (see [The home page](#the-home-page)). |
| `resource::<PostResource>()` | Adds a [resource](resources.md), in the order that the navigation lists them, with its [cluster](#clusters) when it joins one. |
| `page`, `custom_page` | Adds a [schema page](#schema-pages), with its cluster when it joins one, or a [custom page](plugins.md#custom-pages). |
| `page_with`, `custom_page_with` | Adds a schema or custom page at a slug, label, group, sort and badge of this panel's own (see [Pages in several panels](#pages-in-several-panels)). |
| `database_notifications`, `database_notifications_polling_interval`, `without_database_notifications_polling`, `database_notifications_position` | [Database notifications](#database-notifications). |
| `saved_views::<SavedView>()` | Keeps the users' [saved views](#saved-views), and gives every list its Views menu. |
| `activity_log::<ActivityEntry>()`, `activity_log_page`, `activity_log_retention` | Keeps the panel's [activity log](#working-together), with its page and its retention. |
| `discussions::<DiscussionMessage>()`, `discussion_mail` | Keeps the [discussions](#working-together) of the records and pages that have one, and mails their notifications of some reasons. |
| `collaboration_drafts::<CollaborationDraft>()`, `collaboration_draft_retention` | Keeps the drafts of the [collaborative fields](#working-together). |
| `asset_module`, `stylesheet`, `render_hook`, `plugin::<Redirects>()` | Loads an [asset module](plugins.md#asset-modules) and a stylesheet, renders a component in a [render hook](plugins.md#render-hooks), and registers a [plugin](plugins.md#writing-a-plugin). |
| `routes`, `authenticated_routes`, `boot_using` | Adds the application's own routes, for everyone or for logged-in users, under the panel's own path, and a step after the panel boots (see [Plugins](plugins.md)). |
| `readiness_route` | Answers a deploy's [readiness probe](deployment.md#checking-a-release) at `{panel}/ready` with the checks of `halogen:doctor`. |

Every panel has the command palette, the keyboard shortcuts, the drafts and the handling of network failures, which take no option.

As the application boots, the panel checks its ID, its tenancy and its resources' ownership, its tenant domain and billing, its renderer, resources, pages, clusters, dashboards, account pages, navigation, theme, catalogs, key bindings, stores and plugins, and that no other panel of the application shares its ID or its domain and path. When any of them has a problem, the boot fails with a list of every problem, rather than serving a panel that would misbehave (see [the boot check](testing.md#the-boot-check)).
