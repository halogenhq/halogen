use halogen::action::{FormAction, PageAction, PageActionGroup, PageActions};
use halogen::form::{CodeEditor, Form, FormState, Language, Repeater, Section, Select, TextInput, Toggle};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Status};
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
use crate::models::{Post, Publication, Role, Setting, User};
use crate::policies::AdminPolicy;
use crate::{invitations, jobs};

/// What the Settings page edits of the publication's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct Settings {
    pub site_name: String,
    pub tagline: Option<String>,
    pub contact_email: String,
    pub comments_enabled_by_default: bool,
    pub structured_data: Option<String>,
}

/// The publication's settings: a singular resource, which the page reads in `mount` and writes in
/// `submit`, with the tools that keep the website and its staff working in its header, and a test of
/// the mail beside the address it goes out from.
#[halogen::page(
    policy = AdminPolicy::view_settings,
    navigation_icon = Icon::Settings,
    navigation_sort = 1,
    cluster = WebsiteCluster
)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form.components((
            // A settings page reads down its headings, each beside the fields it describes.
            Section::new("Publication")
                .description("The magazine's name, and where readers write to.")
                .aside()
                .inline_label()
                .schema((
                    TextInput::new(Settings::site_name).required().max_length(100),
                    TextInput::new(Settings::tagline).max_length(255),
                    TextInput::new(Settings::contact_email)
                        .email()
                        .required()
                        .helper_text("Where readers write to, and the sender of the magazine's mail.")
                        .hint_action::<SendTestEmail>(),
                    Toggle::new(Settings::comments_enabled_by_default).label("Open new posts for comments"),
                )),
            Section::new("Search engines")
                .description("The publisher's JSON-LD, which the website embeds in every page.")
                .aside()
                .schema((CodeEditor::new(Settings::structured_data)
                    .label("Structured data")
                    .language(Language::Json),)),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<Settings>> {
        let setting = Setting::current().await?;
        Ok(Some(Settings {
            site_name: setting.site_name,
            tagline: setting.tagline,
            contact_email: setting.contact_email,
            comments_enabled_by_default: setting.comments_enabled_by_default,
            structured_data: setting.structured_data,
        }))
    }

    // Two editors may have the settings open at once, and a save waits for the one before it.
    async fn version(_user: &User) -> laravel::Result<Option<String>> {
        let setting = Setting::query()
            .order_by(Setting::id.asc())
            .lock_for_update()
            .first_or_fail()
            .await?;
        Ok(Some(setting.updated_at.to_string()))
    }

    // The upkeep of the website and its staff, which the settings' editors reach for less often than the form.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.group(
            PageActionGroup::new()
                .label("Tools")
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
            .label("Purge the website's cache")
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description("Every page renders afresh on its next visit, which slows the website for a while.")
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
            .label("Rebuild the search index")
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
            .label("Send a test email")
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
        Access::deny("Only editors change the settings.")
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
            .label("Invite staff")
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
