use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, ClientAction, DeleteAction, DeleteBulkAction, EditAction,
    SaveSectionAction, UrlAction, ViewAction,
};
use halogen::activity_log::ActivityUrl;
use halogen::ai::AiAccess;
use halogen::entries::TextEntry;
use halogen::form::{
    CheckboxList, FileUpload, FileVisibility, Form, FormData, Operation, Section, Select, Tab, Tabs, TextInput,
    Textarea,
};
use halogen::relation_manager::RelationManagers;
use halogen::table::{FiltersLayout, ImageColumn, SelectFilter, Sort, SortDirection, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon, Lens, SubNavigation, ability};
use halogen_documents::{EmailDocument, OpenDocument, OpenDocuments, RemakeDocument};
use laravel::db::{Builder, Direction, expr};
use laravel::lang;
use laravel::model::Relation;
use laravel::time::tz;
use serde::{Deserialize, Serialize};

use crate::admin::actions::{
    ChangeRole, DownloadAllFeeStatements, DownloadFeeStatement, DownloadFeeStatements, RegenerateApiToken,
    ResetMultiFactorAuthentication,
};
use crate::admin::documents::FeeStatement;
use crate::admin::navigation::Desk;
use crate::admin::pages::{AccessPage, ContactDetailsPage};
use crate::admin::relation_managers::{BeatsRelationManager, PostsRelationManager, ReviewsRelationManager};
use crate::invitations;
use crate::models::{Category, Post, PostPolicy, Role, User, UserPolicy};
use crate::policies::AdminPolicy;

/// The first 50 of the time zone database's zones whose name holds `search`, as "Europe/Berlin".
async fn time_zones_matching(search: String) -> laravel::Result<Vec<(String, String)>> {
    let search = search.to_lowercase().replace(' ', "_");
    Ok(tz::db()
        .available()
        .map(|zone| zone.as_str().to_owned())
        .filter(|zone| zone.to_lowercase().contains(&search))
        .take(50)
        .map(|zone| (zone.clone(), time_zone_name(&zone)))
        .collect())
}

/// Each of `zones` that the time zone database has, with its name.
async fn time_zone_labels(zones: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
    Ok(zones
        .into_iter()
        .filter(|zone| tz::db().get(zone).is_ok())
        .map(|zone| {
            let name = time_zone_name(&zone);
            (zone, name)
        })
        .collect())
}

/// The staff who read the panel in one of `zones`: those who set it, and for the newsroom's own, those who
/// set none.
fn in_time_zones(query: Builder<User>, _user: &User, zones: &[String]) -> Builder<User> {
    let chosen = User::timezone.is_in(zones.to_vec());
    if zones.iter().any(|zone| zone == NEWSROOM_ZONE) {
        query.filter(chosen | User::timezone.is_null())
    } else {
        query.filter(chosen)
    }
}

/// The zone of a colleague who sets none, the panel's.
const NEWSROOM_ZONE: &str = "Asia/Ho_Chi_Minh";

fn time_zone_name(zone: &str) -> String {
    zone.replace('_', " ")
}

/// What the staff form asks besides the user's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct StaffInput {
    /// The new password typed again, which `confirmed` compares with it, and which nothing stores.
    #[serde(default)]
    pub password_confirmation: String,
}

/// The magazine's staff, the users of the panel. Writers reach only their own record, and a
/// colleague's profile is the read-only form on the View page. An admin restores a colleague's details
/// from their timeline, which keeps no password to restore.
#[halogen::resource(
    model = User,
    policy = UserPolicy,
    without_tenant_scope,
    input = StaffInput,
    slug = "staff",
    restorable,
    model_label = "staff member",
    plural_model_label = "staff",
    navigation_label = "Staff",
    navigation_icon = Icon::Users,
    navigation_group = Desk::Administration,
    record_title_attribute = User::name,
    globally_searchable_attributes = [User::name, User::email]
)]
impl halogen::ResourceHooks for StaffResource {
    fn query(query: Builder<User>, user: Option<&User>, _: &()) -> Builder<User> {
        let Some(user) = user else {
            return halogen::reaches_nothing(query);
        };
        query.when(user.role.is_writer(), |query| query.filter(User::id.eq(user.id)))
    }

    /// A colleague added here is invited, as from the Settings page: the same account, with no
    /// password that someone else typed, and the same mail to set their own. Their beats follow, and
    /// they fill the rest of their profile in once they log in.
    async fn create_record(data: FormData<User>, _input: &StaffInput, _user: &User) -> laravel::Result<User> {
        let name = data.get(User::name).unwrap_or_default();
        let email = data.get(User::email).unwrap_or_default();
        let role = data.get(User::role).unwrap_or(Role::Author);
        invitations::invite(&name, &email, role).await
    }

    /// A staff member's posts go with them, so their posts are handed over first. A bulk delete skips
    /// whoever still has some.
    async fn before_delete(member: &User, _user: &User) -> laravel::Result<()> {
        let posts = Post::query().filter(Post::user_id.eq(member.id)).count().await?;
        if posts > 0 {
            return Err(laravel::abort_with(
                409,
                lang::get!(
                    ":name still writes :count posts. Hand them over before deleting them.",
                    name = member.name,
                    count = posts
                ),
            ));
        }
        Ok(())
    }

    /// A person's settings read down a list of tabs: who they are, how they log in, and the
    /// sections they cover. A new colleague is invited with their name, email, role and beats, and
    /// sets the rest themselves.
    fn form(form: Form<User>) -> Form<User> {
        form.components([Tabs::new()
            .vertical()
            .tab(
                Tab::new("Profile").icon(Icon::User).schema((
                    TextInput::new(User::name).required().max_length(255),
                    TextInput::new(User::email)
                        .email()
                        .required()
                        .max_length(255)
                        .unique()
                        .live_validation(),
                    // Most new staff write; only admins decide otherwise. A role changes later through the
                    // record's own action, which asks the admin to confirm it's them.
                    Select::new(User::role)
                        .enum_options()
                        .required()
                        .default(Role::Author)
                        .editable_for(ability!(UserPolicy::assign_role))
                        .disabled_on(Operation::Edit),
                    Textarea::new(User::bio)
                        .rows(3)
                        .max_length(500)
                        .hidden_on(Operation::Create),
                    // Staff away from the newsroom read every time in their own zone.
                    Select::time_zone(User::timezone)
                        .label("Time zone")
                        .placeholder("Hanoi, the newsroom's")
                        .hidden_on(Operation::Create),
                    // The website shows the portrait too, so it has a public URL.
                    // A round portrait, which the staff page and the website crop alike.
                    FileUpload::new(User::avatar)
                        .avatar()
                        .circle_cropper()
                        .disk("public")
                        .directory("avatars")
                        .visibility(FileVisibility::Public)
                        .max_size(1024)
                        .hidden_on(Operation::Create),
                    // Only the profile tells when the email was verified.
                    TextEntry::new(User::email_verified_at)
                        .label("Email verified")
                        .placeholder("Not verified")
                        .date_time()
                        .visible_on(Operation::View),
                )),
            )
            .tab(
                // An invitee sets their own password, so a new colleague has nothing here yet.
                Tab::new("Security")
                    .icon(Icon::KeyRound)
                    .hidden_on(Operation::Create)
                    .schema((
                        // A new password is saved on its own, without the profile changes still being made.
                        Section::new("Password")
                            .description("Leave it blank to keep the current one")
                            .footer_actions([SaveSectionAction])
                            .schema((
                                TextInput::new(User::password)
                                    .password()
                                    .revealable()
                                    .min_length(8)
                                    .confirmed(),
                                TextInput::new(StaffInput::password_confirmation)
                                    .label("Confirm password")
                                    .password(),
                            )),
                        // Admins rotate a departing writer's token and hand a new colleague theirs. Anyone
                        // else gets neither the section nor its field, and the server ignores a token they
                        // send.
                        Section::new("API access")
                            .description("The magazine's API reads the token")
                            .icon(Icon::Lock)
                            .visible_for(ability!(UserPolicy::manage_api_tokens))
                            .schema([TextInput::new(User::api_token)
                                .label("API token")
                                .password()
                                .revealable()
                                .min_length(32)
                                .max_length(255)
                                .helper_text("Copy a regenerated token before you save: the form shows it once")
                                .suffix_action::<RegenerateApiToken>()
                                .suffix_client_action(ClientAction::copy("Copy", User::api_token).icon(Icon::Copy))]),
                        // Each staff member sets their second factors up on their profile, and a colleague reads
                        // here whether they have. An admin resets them for someone who lost their phone, from the
                        // record's actions.
                        Section::new("Two-factor authentication")
                            .description("Set up on their own profile")
                            .icon(Icon::ShieldCheck)
                            .hidden_on(Operation::Create)
                            .schema([TextEntry::computed(
                                "multi_factor_authentication",
                                User::has_multi_factor_authentication,
                            )
                            .label("Two-factor")
                            .badge()
                            .labels([(true, "Set up"), (false, "Not set up")])
                            .colors([(true, Color::Success), (false, Color::Warning)])]),
                    )),
            )
            .tab(
                // The count follows the boxes as they are ticked.
                Tab::new("Beats")
                    .icon(Icon::Folder)
                    .badge_count(User::categories)
                    .schema([CheckboxList::belongs_to_many(User::categories, Category::name)
                        .label("Beats")
                        .helper_text("The sections they cover")
                        .searchable()
                        .columns(2)]),
            )])
    }

    /// Each member's portrait, role and output, with lines between the figures that are read
    /// across. Only admins see what the magazine paid them.
    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                // The name beside it says who.
                ImageColumn::new(User::avatar)
                    .decorative()
                    .disk("public")
                    .circular()
                    .image_size(32)
                    .default_url("/avatars/default.svg"),
                TextColumn::new(User::name).sortable().searchable(),
                TextColumn::new(User::email).sortable().searchable().toggleable(),
                TextColumn::new(User::role).badge().enum_labels(),
                TextColumn::count(User::posts).label("Posts").numeric(0).sortable(),
                TextColumn::sum(User::posts, Post::fee)
                    .label("Fees")
                    .money("VND")
                    .header_tooltip("What the magazine paid for their posts")
                    .sortable()
                    .visible_for(ability!(PostPolicy::view_fee)),
                TextColumn::avg(User::posts, Post::reading_time)
                    .label("Average reading time")
                    .wrap_header()
                    .width("9rem")
                    .numeric(1)
                    .suffix(" min")
                    .sortable()
                    .toggleable(),
            ))
            .filters((
                TernaryFilter::new(User::email_verified_at)
                    .name("verified")
                    .label("Email verified"),
                // An editor plans a call across the newsroom by the zones that colleagues read the panel in.
                SelectFilter::query("time_zone")
                    .label("Time zone")
                    .multiple()
                    .search_results_with(time_zones_matching)
                    .option_labels_with(time_zone_labels)
                    .query_with(in_time_zones),
            ))
            .filters_layout(FiltersLayout::Dropdown)
    }

    /// The editors thank the busiest writers of the last 90 days at the newsroom's meeting, from the most
    /// posts that readers got down.
    fn lenses() -> Vec<Lens<User>> {
        vec![
            Lens::new("top-writers")
                .label("Top writers")
                .icon(Icon::Trophy)
                .table(|table| {
                    table
                        .columns((
                            ImageColumn::new(User::avatar)
                                .decorative()
                                .disk("public")
                                .circular()
                                .image_size(32)
                                .default_url("/avatars/default.svg"),
                            TextColumn::new(User::name).searchable(),
                            TextColumn::new(User::role).badge().enum_labels(),
                            TextColumn::count(User::recent_posts)
                                .label("Posts in 90 days")
                                .numeric(0),
                            TextColumn::sum(User::recent_posts, Post::fee)
                                .label("Fees in 90 days")
                                .money("VND")
                                .visible_for(ability!(PostPolicy::view_fee)),
                        ))
                        .default_sort_by([Sort::named("output", SortDirection::Desc).order_with(
                            |query: Builder<User>, direction: Direction| {
                                query.order_by(expr(User::recent_posts.count()).order(direction))
                            },
                        )])
                        .empty_state_heading("No posts in the last 90 days")
                })
                .scope(|query: Builder<User>| query.has(User::recent_posts)),
        ]
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_action::<DownloadAllFeeStatements>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<ViewAction>()
                .add::<EditAction>()
                .add::<ChangeRole>()
                .add::<OpenDocument<FeeStatement>>()
                .add::<EmailDocument<FeeStatement>>()
                .add::<RemakeDocument<FeeStatement>>()
                .add::<DownloadFeeStatement>()
                .add::<ResetMultiFactorAuthentication>()
                .add::<halogen::action::ImpersonateAction>()
                .add::<DeleteAction>(),
        )
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(
            BulkActionGroup::new()
                .add_collection::<OpenDocuments<FeeStatement>>()
                .add_collection::<DownloadFeeStatements>()
                .add::<DeleteBulkAction>(),
        )
    }

    /// Admins and the board read what a colleague changed on the Activity page, filtered by them.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_url(
            UrlAction::new("Activity")
                .label("Activity")
                .url_with(|member: &User| ActivityUrl::new().actor(member).url().ok())
                .visible_for(ability!(AdminPolicy::view_activity)),
        )
    }

    /// A writer's posts, the posts they review and their beats, in tabs under the form; read-only on the
    /// View page.
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers
            .add::<PostsRelationManager>()
            .add::<ReviewsRelationManager>()
            .add::<BeatsRelationManager>()
    }

    /// A staff member's pages: their profile, its editing, their contact details, which the
    /// newsroom keeps current on a page of their own, and what their role may do in the panel.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().page::<ContactDetailsPage>().page::<AccessPage>()
    }

    /// An AI client reads who works at the newsroom, never the token of the magazine's own API that an
    /// admin sees on a colleague's profile.
    fn ai() -> AiAccess<Self> {
        AiAccess::read().without_fields([User::api_token])
    }
}
