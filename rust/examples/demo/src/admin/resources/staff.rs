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
use halogen::i18n::Catalog;
use halogen::relation_manager::RelationManagers;
use halogen::table::{FiltersLayout, ImageColumn, SelectFilter, Sort, SortDirection, Table, TernaryFilter, TextColumn};
use halogen::{Color, HasOptions, Icon, Lens, SubNavigation, ability};
use laravel::db::{Builder, Direction, expr};
use laravel::model::Relation;
use laravel::time::tz;
use serde::{Deserialize, Serialize};

use crate::admin::actions::{ChangeRole, DownloadFeeStatement, RegenerateApiToken, ResetMultiFactorAuthentication};
use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::pages::{AccessPage, ContactDetailsPage};
use crate::admin::relation_managers::{BeatsRelationManager, PostsRelationManager, ReviewsRelationManager};
use crate::invitations;
use crate::models::{Category, Post, PostPolicy, Role, User, UserPolicy};
use crate::policies::AdminPolicy;

/// The first 50 of the time zone database's zones whose name holds `search`, as "Europe/Berlin".
pub async fn time_zones_matching(search: String) -> laravel::Result<Vec<(String, String)>> {
    let search = search.to_lowercase().replace(' ', "_");
    Ok(tz::db()
        .available()
        .map(|zone| zone.as_str().to_owned())
        .filter(|zone| zone.to_lowercase().contains(&search))
        .take(50)
        .map(|zone| (zone.clone(), time_zone_name(&zone)))
        .collect())
}

/// The name of `zone`, when the time zone database has it.
pub async fn time_zone_label(zone: String) -> laravel::Result<Option<String>> {
    Ok(tz::db().get(&zone).is_ok().then(|| time_zone_name(&zone)))
}

/// Each of `zones` that the time zone database has, with its name.
pub async fn time_zone_labels(zones: Vec<String>) -> laravel::Result<Vec<(String, String)>> {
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
    model_label = Newsroom::StaffModel,
    plural_model_label = Newsroom::StaffPlural,
    navigation_label = Newsroom::StaffNavigation,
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
    async fn create_record(data: FormData<User>, _user: &User) -> laravel::Result<User> {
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
                Newsroom::StaffStillWrites.message_with(&[("name", &member.name), ("count", &posts)]),
            ));
        }
        Ok(())
    }

    /// A person's settings read down a list of tabs: who they are, how they log in, and the
    /// sections they cover. A new colleague is invited with their name, email, role and beats, and
    /// sets the rest themselves.
    fn form(form: Form<User>) -> Form<User> {
        form.components((Tabs::new()
            .vertical()
            .tab(
                Tab::new(Newsroom::StaffProfile).icon(Icon::User).schema((
                    TextInput::new(User::name).required().max_length(255),
                    TextInput::new(User::email)
                        .email()
                        .required()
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
                    Select::new(User::timezone)
                        .label(Newsroom::StaffTimeZone)
                        .search_results_with(time_zones_matching)
                        .option_label_with(time_zone_label)
                        .placeholder(Newsroom::StaffHanoi)
                        .helper_text(Newsroom::StaffTimeZoneHelp)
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
                        .label(Newsroom::StaffEmailVerified)
                        .placeholder(Newsroom::StaffNotVerified)
                        .date_time()
                        .visible_on(Operation::View),
                )),
            )
            .tab(
                // An invitee sets their own password, so a new colleague has nothing here yet.
                Tab::new(Newsroom::StaffSecurity)
                    .icon(Icon::KeyRound)
                    .hidden_on(Operation::Create)
                    .schema((
                        // A new password is saved on its own, without the profile changes still being made.
                        Section::new(Newsroom::StaffPassword)
                            .description(Newsroom::StaffPasswordHelp)
                            .footer_actions([SaveSectionAction])
                            .schema((
                                TextInput::new(User::password)
                                    .password()
                                    .revealable()
                                    .min_length(8)
                                    .confirmed(),
                                TextInput::new(StaffInput::password_confirmation)
                                    .label(Newsroom::StaffConfirmPassword)
                                    .password(),
                            )),
                        // Admins rotate a departing writer's token and hand a new colleague theirs. Anyone
                        // else gets neither the section nor its field, and the server ignores a token they
                        // send.
                        Section::new(Newsroom::StaffApiAccess)
                            .description(Newsroom::StaffApiAccessHelp)
                            .icon(Icon::Lock)
                            .visible_for(ability!(UserPolicy::manage_api_tokens))
                            .schema((TextInput::new(User::api_token)
                                .label(Newsroom::StaffApiToken)
                                .min_length(32)
                                .max_length(255)
                                .helper_text(Newsroom::StaffApiTokenHelp)
                                .suffix_action::<RegenerateApiToken>()
                                .suffix_client_action(
                                    ClientAction::copy(Newsroom::StaffCopyToken, User::api_token).icon(Icon::Copy),
                                ),)),
                        // Each staff member sets their second factors up on their profile, and a colleague reads
                        // here whether they have. An admin resets them for someone who lost their phone, from the
                        // record's actions.
                        Section::new(Newsroom::StaffMfa)
                            .description(Newsroom::StaffMfaHelp)
                            .icon(Icon::ShieldCheck)
                            .hidden_on(Operation::Create)
                            .schema((TextEntry::computed(
                                "multi_factor_authentication",
                                User::has_multi_factor_authentication,
                            )
                            .label(Newsroom::StaffSecondFactor)
                            .badge()
                            .labels([(true, Newsroom::StaffMfaSetUp), (false, Newsroom::StaffMfaNotSetUp)])
                            .colors([(true, Color::Success), (false, Color::Warning)]),)),
                    )),
            )
            .tab(
                // The count follows the boxes as they are ticked.
                Tab::new(Newsroom::StaffBeats)
                    .icon(Icon::Folder)
                    .badge_count(User::categories)
                    .schema((CheckboxList::belongs_to_many(User::categories, Category::name)
                        .label(Newsroom::StaffBeats)
                        .helper_text(Newsroom::StaffBeatsHelp)
                        .searchable()
                        .columns(2),)),
            ),))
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
                TextColumn::new(User::role).badge().labels(Role::options()),
                TextColumn::count(User::posts)
                    .label(Newsroom::StaffPosts)
                    .numeric(0)
                    .sortable(),
                TextColumn::sum(User::posts, Post::fee)
                    .label(Newsroom::StaffFees)
                    .money("VND")
                    .header_tooltip(Newsroom::StaffFeesHelp)
                    .visible_for(ability!(PostPolicy::view_fee)),
                TextColumn::avg(User::posts, Post::reading_time)
                    .label(Newsroom::StaffAverageReadingTime)
                    .wrap_header()
                    .numeric(1)
                    .suffix(Newsroom::MinutesAfter)
                    .tooltip(Newsroom::StaffReadingTimeHelp)
                    .toggleable(),
            ))
            .filters((
                TernaryFilter::new(User::email_verified_at)
                    .name("verified")
                    .label(Newsroom::StaffEmailVerified),
                // An editor plans a call across the newsroom by the zones that colleagues read the panel in.
                SelectFilter::query("time_zone")
                    .label(Newsroom::StaffTimeZone)
                    .multiple()
                    .search_results_with(time_zones_matching)
                    .option_labels_with(time_zone_labels)
                    .query_with(in_time_zones),
            ))
            .filters_layout(FiltersLayout::Dropdown)
    }

    /// The editors thank the quarter's busiest writers at the newsroom's meeting, from the most posts that
    /// readers got down.
    fn lenses() -> Vec<Lens<User>> {
        vec![
            Lens::new("top-writers")
                .label(Newsroom::StaffTopWriters)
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
                            TextColumn::new(User::role).badge().labels(Role::options()),
                            TextColumn::count(User::posts_this_quarter)
                                .label(Newsroom::StaffPostsThisQuarter)
                                .numeric(0),
                            TextColumn::sum(User::posts_this_quarter, Post::fee)
                                .label(Newsroom::StaffFeesThisQuarter)
                                .money("VND")
                                .visible_for(ability!(PostPolicy::view_fee)),
                        ))
                        .default_sort_by([Sort::named("output", SortDirection::Desc).query_with(
                            |query: Builder<User>, direction: Direction| {
                                query.order_by(expr(User::posts_this_quarter.count()).order(direction))
                            },
                        )])
                        .empty_state_heading(Newsroom::StaffNoPostsThisQuarter)
                })
                .query_with(|query: Builder<User>, _: &User| query.has(User::posts_this_quarter)),
        ]
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<ViewAction>()
                .add::<EditAction>()
                .add::<ChangeRole>()
                .add::<DownloadFeeStatement>()
                .add::<ResetMultiFactorAuthentication>()
                .add::<halogen::action::ImpersonateAction>()
                .add::<DeleteAction>(),
        )
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }

    /// Admins and the board read what a colleague changed on the Activity page, filtered by them.
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add_url(
                UrlAction::new("Activity")
                    .label(Newsroom::ActivityTitle)
                    .url_with(|member: &User| ActivityUrl::new().actor(member).url().ok())
                    .visible_for(ability!(AdminPolicy::view_activity)),
            )
            .add::<EditAction>()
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
