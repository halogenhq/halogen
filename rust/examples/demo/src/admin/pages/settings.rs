use halogen::action::{FormAction, PageAction, PageActionGroup, PageActions};
use halogen::form::{CodeEditor, Form, FormState, Language, Repeater, Section, Select, TextInput, Toggle};
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
use halogen_settings::{Group, Store};
use laravel::auth::Access;
use laravel::cache;
use laravel::db;
use laravel::db::Json;
use laravel::mail::{self, Message};
use laravel::rate_limit::Limit;
use laravel::time::ToSpan;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::admin::navigation::WebsiteCluster;
use crate::admin::newsroom::Newsroom;
use crate::models::{Post, Publication, Records, Role, User};
use crate::policies::AdminPolicy;
use crate::{invitations, jobs};

/// The publication's settings, a group of the Settings plugin, which its Settings page edits and the
/// website reads.
#[derive(Input, Serialize, Deserialize)]
pub struct Settings {
    pub site_name: String,
    pub tagline: Option<String>,
    /// Where readers write to the newsroom, and the sender of the magazine's mail.
    pub contact_email: String,
    /// Whether a new post opens for comments.
    pub comments_enabled_by_default: bool,
    /// The publisher's JSON-LD, which the website embeds in every post.
    pub structured_data: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            site_name: "The Forge".to_owned(),
            tagline: None,
            contact_email: "newsroom@example.com".to_owned(),
            comments_enabled_by_default: true,
            structured_data: None,
        }
    }
}

impl Group for Settings {
    const NAME: &'static str = "publication";
}

/// The publication's settings, which every title shares, over the Settings plugin's store, with the
/// tools that keep the website and its staff working in its header, and a test of the mail beside the
/// address it goes out from.
#[halogen::page(
    title = Newsroom::SettingsTitle,
    policy = AdminPolicy::view_settings,
    store = Store<Settings>,
    navigation_icon = Icon::Settings,
    navigation_sort = 1,
    cluster = WebsiteCluster
)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form.components((
            // A settings page reads down its headings, each beside the fields it describes.
            Section::new("Publication")
                .description(Newsroom::SettingsPublicationDescription)
                .aside()
                .inline_label()
                .schema((
                    TextInput::new(Settings::site_name)
                        .label(Newsroom::SettingsSiteName)
                        .required()
                        .max_length(100),
                    TextInput::new(Settings::tagline)
                        .label(Newsroom::SettingsTagline)
                        .max_length(255),
                    TextInput::new(Settings::contact_email)
                        .label(Newsroom::SettingsContactEmail)
                        .email()
                        .required()
                        .helper_text(Newsroom::SettingsContactEmailHelp)
                        .hint_action::<SendTestEmail>(),
                    Toggle::new(Settings::comments_enabled_by_default).label(Newsroom::SettingsCommentsEnabled),
                )),
            Section::new("Search engines")
                .description(Newsroom::SettingsSearchEnginesDescription)
                .aside()
                .schema((CodeEditor::new(Settings::structured_data)
                    .label(Newsroom::SettingsStructuredData)
                    .language(Language::Json),)),
        ))
    }

    // The upkeep of the website and its staff, which the settings' editors reach for less often than the form.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.group(
            PageActionGroup::new()
                .label(Newsroom::SettingsTools)
                .icon(Icon::Wrench)
                .button()
                .outlined()
                .add::<InviteStaff>()
                .add::<PurgeCache>()
                .add::<RebuildSearchIndex>(),
        )
    }

    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(editors(user))
    }
}

/// The generation of the website's page cache: the website keys each cached page by it, so a new
/// generation makes every page render afresh.
pub const PAGE_CACHE_GENERATION: &str = "website:pages:generation";

/// Starts a new generation of the website's page cache, so that readers get fresh pages, such as
/// after a correction.
#[derive(Action)]
pub struct PurgeCache;

impl PageAction<SettingsPage> for PurgeCache {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label(Newsroom::SettingsPurgeCache)
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description(Newsroom::SettingsPurgeCacheDescription)
            .authorization_tooltip()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(editors(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        cache::increment_or_add(PAGE_CACHE_GENERATION, 1, 365.days()).await?;
        Ok(ActionResult::success("The website's cache was purged."))
    }
}

/// Puts every post of the title into the website's search index again, as each save does for its own post, such as
/// after the search engine's settings change. A title's archive takes longer than a request, so it runs on the
/// search queue's own worker, one rebuild at a time, for up to half an hour.
#[derive(Action)]
pub struct RebuildSearchIndex;

impl PageAction<SettingsPage> for RebuildSearchIndex {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label(Newsroom::RebuildSearchIndex)
            .icon(Icon::ScanSearch)
            .requires_confirmation()
            .modal_description("Every post of the title goes into the website's search again, in the background.")
            .queue("search")
            .timeout(30.minutes())
            .without_overlapping()
            .authorization_tooltip()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(editors(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let posts = Post::query()
            .filter(Post::publication_id.eq(halogen::tenancy::key::<Publication>()?))
            .pluck(Post::id)
            .await?;
        for post in &posts {
            jobs::reindex(*post).await?;
        }
        Ok(ActionResult::success(match posts.len() {
            1 => "The search index holds the title's one post.".to_owned(),
            count => format!("The search index holds the title's {count} posts."),
        }))
    }
}

/// Sends the editor an email from the contact address as the form holds it, before they save it, to
/// check that the publication's mail goes out from there, five times an hour at most, so that a mail
/// provider never takes the publication for a spammer.
#[derive(Action)]
pub struct SendTestEmail;

impl FormAction<Settings> for SendTestEmail {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label(Newsroom::SettingsSendTestEmail)
            .rate_limit(Limit::per_hour(5))
            .rate_limited_notification_with(|wait| {
                Notification::new("Five test emails an hour")
                    .body(format!(
                        "Send the next one in {} minutes.",
                        wait.as_millis().div_ceil(60_000)
                    ))
                    .status(Status::Warning)
            })
    }

    async fn authorize(user: &User, _settings: Option<&Settings>) -> laravel::Result<Access> {
        Ok(editors(user))
    }

    async fn handle(state: &mut FormState<Settings>, user: &User) -> laravel::Result<ActionResult> {
        let from = state.get(Settings::contact_email).unwrap_or_default();
        Rules::new()
            .field("contact_email", [Rule::required(), Rule::email()])
            .label("contact_email", "contact address")
            .validate(&Map::from_iter([(
                "contact_email".to_owned(),
                Value::from(from.as_str()),
            )]))
            .await?;
        let site_name = state.get(Settings::site_name).unwrap_or_default();
        let message = Message::new()
            .from(from.as_str())
            .subject(format!("A test email from {site_name}"))
            .text("The publication's mail settings work.");
        mail::to(user).send(message).await?;
        Ok(ActionResult::success(format!("Test email sent to {}.", user.email)))
    }
}

fn editors(user: &User) -> Access {
    if AdminPolicy::update_settings(user) {
        Access::allow()
    } else {
        Access::deny(Records::EditorsChangeSettings.message())
    }
}

/// A new staff member that [`InviteStaff`] invites.
#[derive(Clone, Debug, PartialEq, Input, Serialize, Deserialize)]
pub struct Invitee {
    pub name: String,
    pub email: String,
    pub role: Role,
}

/// The new staff members that [`InviteStaff`] invites.
#[derive(Input, Serialize, Deserialize)]
pub struct InviteStaffInput {
    pub staff: Json<Vec<Invitee>>,
}

/// Invites new staff, each through the invitation that Staff's Create page sends too: an account
/// and a mail whose link leads to the panel's password reset, where they set their password. The
/// colleagues are invited together or not at all, by an admin who confirmed it's them first, since
/// each invitation opens an account.
#[derive(Action)]
pub struct InviteStaff;

impl PageAction<SettingsPage> for InviteStaff {
    type Input = InviteStaffInput;

    fn definition(definition: ActionDefinition<(), InviteStaffInput>) -> ActionDefinition<(), InviteStaffInput> {
        definition
            .label(Newsroom::SettingsInviteStaff)
            .icon(Icon::UserPlus)
            .slide_over()
            .modal_submit_action_label("Send invitations")
            .schema((Repeater::new(InviteStaffInput::staff)
                .schema(|invitee: Form<Invitee>| {
                    invitee.columns(2).components((
                        TextInput::new(Invitee::name).required().max_length(255),
                        TextInput::new(Invitee::email).email().required().max_length(255),
                        Select::new(Invitee::role)
                            .enum_options()
                            .required()
                            .default(Role::Author),
                    ))
                })
                .item_label(Invitee::name)
                .add_action_label("Add a colleague")
                .min_items(1)
                .max_items(10),))
            .requires_password_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(AdminPolicy::invite_staff(user))
    }

    async fn handle(_user: &User, input: InviteStaffInput) -> laravel::Result<ActionResult> {
        let invitees = input.staff.0;
        let mut errors = InvalidInput::new();
        for (index, invitee) in invitees.iter().enumerate() {
            let email = invitee.email.trim().to_lowercase();
            let repeated = invitees[..index]
                .iter()
                .any(|earlier| earlier.email.trim().eq_ignore_ascii_case(&email));
            if repeated || User::query().filter(User::email.eq(email.as_str())).exists().await? {
                errors.add(format!("staff.{index}.email"), "This colleague already has an account.");
            }
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }

        db::transaction(async |_| {
            for invitee in &invitees {
                invitations::invite(&invitee.name, &invitee.email, invitee.role).await?;
            }
            Ok(())
        })
        .await?;
        Ok(ActionResult::success(format!(
            "{} invited.",
            invitation_count(invitees.len())
        )))
    }
}

fn invitation_count(count: usize) -> String {
    match count {
        1 => "1 colleague".to_owned(),
        count => format!("{count} colleagues"),
    }
}
