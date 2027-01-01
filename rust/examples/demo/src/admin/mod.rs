pub mod actions;
pub mod assistant;
pub mod auth;
pub mod backup;
pub mod blocks;
pub mod dashboard;
pub mod documents;
pub mod emails;
pub mod feature_flags;
pub mod health;
pub mod navigation;
pub mod operations;
pub mod pages;
pub mod permissions;
pub mod photos;
pub mod profile;
pub mod redirects;
pub mod relation_managers;
pub mod resources;
pub mod room_return;
pub mod topics;
pub mod webhooks;
pub mod widgets;

use halogen::accounts::social::Provider;
use halogen::accounts::{AppAuthentication, EmailAuthentication, MultiFactorAuthentication, PasskeyAuthentication};
use halogen::ai::Mcp;
use halogen::api::Api;
use halogen::assistant::Assistant;
use halogen::form::FormDefaults;
use halogen::widgets::CustomWidget;
use halogen::{
    Colors, DiscussionReason, HasLabel, Icon, IconAlias, MenuItem, NavigationGroup, NavigationItem, Panel,
    ResourcePage, SubNavigationPosition, ThemeColor, ability,
};
use halogen_barcodes::Barcodes;
use halogen_forge_theme::Forge;
use halogen_headline_notice::HeadlineNotice;
use halogen_maps::Maps;
use halogen_signature::Signatures;
use halogen_translatable::Translatable;
use laravel::http::StatusCode;
use laravel::http::middleware::CacheHeaders;
use laravel::time::ToSpan;

use self::actions::{ClearMyDrafts, ResetDemo};
use self::auth::StaffLogin;
use self::navigation::Desk;
use self::pages::{EditPublicationProfilePage, PurgeCache, RegisterPublicationPage};
use self::resources::{PostResource, Shelf};
use self::widgets::{NextMeetupData, PostsPerWeek, WriterFees};
use crate::models::{
    AccessToken, ActivityEntry, CollaborationDraft, Conversation, DashboardLayout, DatabaseNotification,
    DiscussionMessage, DiscussionMute, Issue, Meetup, OauthClient, PostPolicy, Publication, SavedView, Screen, User,
};
use crate::policies::{AdminPolicy, PortalPolicy};
use crate::renderer::ForgeRenderer;
use crate::write;

// What the assistant and the staff's AI clients read of how the newsroom works.
const WORKFLOW: &str = "A post goes from a writer's draft to review, where an editor takes it on, then to ready, and only \
                        an editor publishes it.";

/// The Forge's panel, where the magazine's staff run its newsroom, events and audience.
pub fn panel() -> Panel<User> {
    let renderer = ForgeRenderer::chosen();
    // The panel takes the magazine's name, "The Forge", from `APP_NAME`.
    let panel = renderer
        .draw(Panel::new(ability!(AdminPolicy::view_panel)))
        // The sections' swatches, as the theme's chart colors draw their series, and the logo's color, which draws the
        // meetups on their calendar.
        .colors(
            Colors::new()
                .register("teal", "#1d9999")
                .register("orange", "#d27908")
                .register("chlorine", "#c9f31d"),
        )
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("2rem")
        // The anvil alone, where the sidebar collapsed to its icons has no room for the wordmark.
        .brand_logo_collapsed("/logo-mark.svg")
        .favicon("/favicon.ico")
        // Staff add the panel to their phones' home screens, where it opens as an app in the page's colors.
        .touch_icon("/apple-touch-icon.png")
        .manifest()
        .theme_color(ThemeColor::new("#fafaf9").dark("#10110f"))
        // Staff tell a laptop's newsroom from the public one, which wears no badge.
        .environment_indicator()
        // The way home in the sidebar wears the anvil of the magazine's logo, in the line of the panel's other icons.
        .icons([(IconAlias::DashboardNavigationItem, Icon::Anvil)])
        // The login page tells whoever lands on it that the panel is the staff's. Staff reset their
        // password, which is how an invitee sets theirs, and verify their email before they use the
        // panel, and a new address on their profile only once its link is opened.
        .login::<StaffLogin>()
        .password_reset()
        .email_verification()
        .email_change_verification()
        // Staff sign in with their GitHub account, whose button shows once `GITHUB_CLIENT_ID` and
        // `GITHUB_CLIENT_SECRET` are set: the public deployment has no OAuth app, so it shows none.
        .social_login([Provider::github()])
        // Admins act as a writer from the Staff list to see what they see.
        .impersonation()
        // The publisher's titles, The Forge and The Anvil: each owns its posts, sections, tags, newsletter and
        // readers, under `/admin/forge` and `/admin/anvil`, and the staff switch between the titles they work for
        // in the publication menu, where the admins launch a title and edit the current one's profile.
        .tenant::<Publication>()
        .tenant_registration::<RegisterPublicationPage>()
        .tenant_profile::<EditPublicationProfilePage>();
    // Staff log in with a second factor that they set up on their profile: their authenticator app, with
    // recovery codes for a lost phone, a code by email, or a passkey, which also signs them in without a password.
    // Admins and editors must have one. A public deployment's visitors share its accounts, where one visitor's second
    // factor would lock the others out, and whose profiles would list each other's devices. The staff's own laptops
    // log them out after half an hour without work, since readers' addresses and drafts under embargo are a tab away.
    let panel = match auth::shared_account() {
        Some(_) => panel.without_devices(),
        None => panel
            .idle_timeout(30.minutes())
            .login_lifetime(12.hours())
            .multi_factor_authentication(
                MultiFactorAuthentication::new()
                    .app(AppAuthentication::new().recoverable())
                    .email(EmailAuthentication::new())
                    .passkeys(PasskeyAuthentication::new())
                    .required_for(AdminPolicy::requires_multi_factor_authentication),
            )
            .passkey_login(),
    };
    // The visitors of a public deployment start its data over themselves.
    let panel = match ResetDemo::command() {
        Some(_) => panel.user_menu_items([MenuItem::action::<ResetDemo>()]),
        None => panel,
    };
    panel
        .database_transactions()
        // The magazine's four desks. Every desk folds away: each role works at one or two of them.
        // Most staff work at the first desks, so Administration starts collapsed.
        .navigation_groups([
            NavigationGroup::new(Desk::Newsroom).icon(Icon::Newspaper).collapsible(),
            NavigationGroup::new(Desk::Events)
                .icon(Icon::CalendarDays)
                .collapsible(),
            NavigationGroup::new(Desk::Audience).icon(Icon::Mail).collapsible(),
            NavigationGroup::new(Desk::Administration)
                .icon(Icon::Settings)
                .collapsed(),
        ])
        // Writers start a post from the sidebar, wherever they are.
        .navigation_item(
            NavigationItem::new("New post")
                .url_with(|_| PostResource::url(ResourcePage::Create))
                .icon(Icon::FilePlus)
                .group(Desk::Newsroom)
                .sort(1)
                .visible_for(ability!(PostPolicy::create)),
        )
        .navigation_item(
            NavigationItem::new("Analytics")
                .url("https://analytics.google.com/")
                .open_url_in_new_tab()
                .icon(Icon::ChartLine)
                .group(Desk::Administration)
                .visible_for(ability!(AdminPolicy::view_analytics)),
        )
        // Admins and the board review the day's changes from the Administration desk, beside the newsroom's settings.
        .navigation_item(NavigationItem::activity().group(Desk::Administration))
        // A record's pages and the Website's sit in a row above the page, which leaves an editor's form and its aside
        // the window's width beside the sidebar.
        .sub_navigation_position(SubNavigationPosition::Top)
        .user_menu_items([
            MenuItem::new("Style guide")
                .url("/style-guide")
                .open_url_in_new_tab()
                .icon(Icon::BookOpen)
                .visible_for(ability!(AdminPolicy::view_style_guide)),
            // Writers pitch and draft in the contributors' portal, which their session opens as it is.
            MenuItem::new("Contributor portal")
                .url(write::PATH)
                .icon(Icon::PenLine)
                .visible_for(ability!(PortalPolicy::view_portal)),
        ])
        // Writers start their pitches over, apart from the links above.
        .user_menu_items([MenuItem::action::<ClearMyDrafts>()])
        .user_name_with(|user: &User| format!("{} ({})", user.name, user.role.label()))
        .user_avatar_with(User::avatar_url)
        // Posts, meetups and issues are scheduled to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        // Writers attach photos straight from their cameras, which a save over the server's 16 MB refuses.
        .error_notification(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Too large to save",
            "Images must be under 16 MB: export a smaller one and try again",
        )
        .database_notifications::<DatabaseNotification>()
        // A post's writer and editors talk it over in its review thread, and the editors plan each newsletter issue in
        // its own; a mention notifies only those who may read the post or the issue, and says whom it didn't. A mention
        // goes by email too, so that the editors whom a contributor asks in a review thread hear of it away from the
        // desk; a reply stays in the bell.
        .discussions::<DiscussionMessage>()
        .discussion_mail([DiscussionReason::Mention])
        .discussion_mutes::<DiscussionMute>()
        // Editors and moderators work the same lists and posts: a post or a comment that one of them changes shows in
        // the others' lists, badges and dashboards, two editors on one post see each other and each other's saves, and
        // a writer whose post an editor publishes sees it as a toast.
        .broadcasting()
        // Moderators keep their sweeps of the comments, and editors share their slices of the posts with the newsroom.
        .saved_views::<SavedView>()
        // Each of the staff arranges the home and the audience's desk for their own morning.
        .dashboard_layouts::<DashboardLayout>()
        // The posts list shows it already, so whoever wants it in the morning too adds it.
        .widget_with::<PostsPerWeek>(|widget| widget.hidden_by_default())
        // The writer and the editor of a post in review write its article together, in a draft that reaches the post only
        // when one of them saves; a draft that nobody touched for a month goes with the schedule's `halogen:prune`.
        .collaboration_drafts::<CollaborationDraft>()
        // Every write, action and login lands in the newsroom's activity log, with the fields it changed: a post's
        // View page shows its own history, and admins and the board review the day's changes on the Activity page.
        // The magazine keeps a year of it, which the schedule's `halogen:prune` holds to.
        .activity_log::<ActivityEntry>()
        .activity_log_page(ability!(AdminPolicy::view_activity))
        .activity_log_export(ability!(AdminPolicy::export_activity))
        .activity_log_retention(1.year())
        // Staff let AI clients such as Claude Code work in the newsroom as them, with personal access tokens that
        // they create on their profile, read-only or narrowed to a few resources, for at most 90 days; an admin
        // revokes a colleague's from their Staff page, and the schedule's `halogen:prune` clears the expired ones.
        .access_tokens::<AccessToken>()
        // Staff connect Claude and ChatGPT to the newsroom's MCP server, which acts as them within what they allow on
        // the consent page, and revoke a client from their account. A client that predates metadata documents
        // registers itself. An admin's agent purges the page cache from Settings, once the admin confirms it.
        .oauth::<OauthClient>()
        .dynamic_client_registration()
        .mcp(Mcp::new().instructions(WORKFLOW).action::<PurgeCache>())
        // The newsroom's scripts, the weekly digest and the moderators' hourly sweep, call `/admin/{title}/api` with a
        // staff member's personal access token. A client that a member connects with OAuth asks again for the API,
        // apart from the MCP server, and its token works at the one that it asked for.
        .api(Api::new())
        // Staff ask the assistant about the newsroom in their own words, and approve each write it proposes. Without
        // `AI_PROVIDER`, a script of The Forge's own answers its few questions, so local runs and CI need no key. The
        // public demo names a model, and its visitors share the staff's accounts, so each spends little a day.
        .conversations::<Conversation>()
        // A screen that someone saves keeps its queries alone, which each viewer's own reads fill.
        .screens::<Screen>()
        .assistant(
            Assistant::new()
                .share_screens_for(ability!(AdminPolicy::share_screens))
                // A screen shows the fees to the staff who may read them, as the dashboard does.
                .widget::<PostsPerWeek>()
                .widget_with::<WriterFees>(|widget| widget.visible_for(ability!(PostPolicy::view_fee)))
                .instructions(WORKFLOW)
                .suggestions_with(|user: &User| assistant::suggestions(user.role))
                .provider_with(async |user: &User| assistant::provider(user.role).await)
                .daily_token_budget(50_000),
        )
        // The browser revalidates the panel's pages, and never stores those of a logged-in user, which
        // set their `Cache-Control` first.
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
        // The newsroom works on Hanoi time, and staff who work away from it on their own.
        .timezone("Asia/Ho_Chi_Minh")
        .timezone_with(|user: &User| user.timezone.clone())
        // A notification to a staff member reads in their language, whoever sends it.
        .preferred_locale_with(|user: &User| Some(user.locale.clone()))
        // A tenant is a publication, in English as in Vietnamese.
        .translations(
            "en",
            include_str!("../../../../../examples/forge/lang/overrides/en.json"),
        )
        .translations(
            "vi",
            include_str!("../../../../../examples/forge/lang/overrides/vi.json"),
        )
        // The newsletter goes out in English and in Vietnamese, each reader's in the language they took.
        .content_locale("en", "English")
        .content_locale("vi", "Vietnamese")
        // A Hanoi newsroom: the staff member's language, or else the browser's first, such as `vi-VN`,
        // which Halogen matches to the `vi` messages.
        .locale_with(|request, user: Option<&User>| match user {
            Some(user) => Some(user.locale.clone()),
            None => {
                let language = request.header("accept-language")?.split([',', ';']).next()?;
                Some(language.trim().to_owned())
            }
        })
        .dashboard::<dashboard::AdminDashboard>()
        .dashboard::<dashboard::AudienceDashboard>()
        .resource::<resources::PostResource>()
        // The archive: the posts published more than 90 days ago, beside the whole shelf.
        .configured_resource(PostResource::with_configuration(Shelf::Archived))
        .resource::<resources::CommentResource>()
        .resource::<resources::CategoryResource>()
        .resource::<resources::TagResource>()
        .resource::<resources::MediaResource>()
        .resource::<resources::MeetupResource>()
        .resource::<resources::AgendaItemResource>()
        .resource::<resources::VenueResource>()
        .resource::<resources::SubscriberResource>()
        .resource::<resources::IssueResource>()
        .resource::<resources::DeliveryResource>()
        .resource::<resources::StaffResource>()
        .page::<pages::SettingsPage>()
        .profile::<profile::ProfilePage>()
        // The profile's section says why staff don't delete their own accounts.
        .account_deletion_for(ability!(AdminPolicy::delete_own_account))
        // The renderer's asset module, which Vite builds from `examples/forge/frontend` into a directory of its own with
        // its manifest, and the theme that Tailwind compiles from its components' utilities; the repository keeps both
        // built. The module lists what its `halogen-extensions.ts` registers, and the boot fails on a component that it
        // leaves out.
        .asset_module(renderer.asset_module().components([NextMeetupData::COMPONENT]))
        .theme(renderer.theme())
        .theme_preset::<Forge>()
        // A post whose headline changes keeps its old address, in the Website cluster beside the publication's settings,
        // with the addresses that readers missed.
        .plugin_with(redirects::redirects())
        // The writer of a headline reads that a better one breaks no link, and the editors open Search Console.
        .plugin_with(HeadlineNotice::<PostResource>::default().navigation_group(Desk::Administration))
        .plugin_with(health::health())
        // The admins' backups of the database and the covers, with an item of their own at the desk, so that the
        // sidebar counts a destination that missed its night's archive.
        .plugin_with(backup::backup())
        // The queue that sends the issues and the exports, the jobs that failed for good or finished, the schedule's
        // tasks and the rebuild of the search index, for the editors and the admins, in the Operations cluster.
        .plugin_with(operations::operations())
        // The syndication partners that hear of each post, and the calls of the newsletter's provider, beside them.
        .plugin_with(webhooks::webhooks())
        // What the editor-in-chief opens to the writers one at a time, in the same cluster.
        .plugin_with(feature_flags::feature_flags())
        // The editor-in-chief narrows what each persona's role may do on the Roles page, beside Staff.
        .plugin_with(permissions::permissions())
        // The writers' fee statements that the admins opened or sent, each as the writer got it.
        .plugin_with(documents::documents())
        // Their assistant and AI clients say who may do what. Every other plugin's records stay closed to AI.
        .resources_with(|resource, additions| match resource.slug() {
            "roles" => additions.open_to_ai(),
            _ => additions,
        })
        // The meetups' topics in English and Vietnamese, which the editors keep on a page of the Events desk.
        .plugin_with(topics::plugin())
        // The meetups' photos, which the community team adds to a meetup and the editors keep on a page of the Events
        // desk.
        .plugin_with(photos::plugin())
        // The email that confirms a reader's address, which the community team words for each title at the Audience desk.
        .plugin_with(emails::emails())
        // The venues on OpenStreetMap, where organisers pin them.
        .plugin::<Maps>()
        // The QR code on a meetup's page.
        .plugin::<Barcodes>()
        // The venue's caretaker signs on the organiser's tablet that the room is back in good order, and the picture
        // stays on the private disk.
        .plugin_with(Signatures::new().disk("local").owner::<Meetup>())
        // The publication's settings, which the Settings page edits and the website reads, in the plugin's table.
        .plugin::<halogen_settings::Settings>()
        // The issues' preheaders go through Spatie's laravel-translatable, as the rest of the newsroom's code reads them.
        .plugin_with(Translatable::new().model::<Issue>())
        // A writer's covers and content images that wait for a save, so that abandoned drafts can't
        // fill the newsroom's disk.
        .max_pending_upload_bytes(64 * 1024 * 1024)
        // The newsroom's log shows what the strict policy refused, as when a plugin's update injects a style.
        .content_security_policy_report_to_panel()
        // Licensed covers that wait for a save and the subscribers' workbooks stay on the private disk,
        // which the deploy points at a private bucket.
        .files_disk("local")
        // The mailing service picks a workbook of readers' addresses up the day it's exported, so the
        // addresses leave the disk two days later rather than after a week.
        .exports_retention(2.days())
        // The deploy sends traffic to a release once its tables are migrated and its disk takes a
        // write.
        .readiness_route()
        // An editor opens the posts from a link many times a day, so a deploy that sets `INERTIA_SSR` sends the rows
        // with the page.
        .ssr()
}
