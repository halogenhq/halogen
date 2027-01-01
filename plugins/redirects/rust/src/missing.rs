use std::marker::PhantomData;

use halogen::action::{Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction};
use halogen::ai::AiAccess;
use halogen::form::{Form, Select};
use halogen::table::{Collation, Is, SortDirection, Tab, Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Fail, Icon, Input, Placement};
use laravel::auth::Access;
use laravel::lang;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::resource::leads_to;
use crate::{MissingPage, MissingPagePolicy, Redirect, RedirectPolicy, RedirectStatus, RedirectsUser, Settings, rules};

/// The addresses that visitors asked for and that the website has no page at, the most wanted first.
#[halogen::resource(
    model = MissingPage,
    policy = MissingPagePolicy,
    without_tenant_scope,
    model_label = "missing page",
    plural_model_label = "missing pages",
    navigation_label = "Missing pages",
    navigation_icon = Icon::SearchX,
    record_title_attribute = MissingPage::path,
    configuration = Placement,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: RedirectsUser> halogen::ResourceHooks for MissingPageResource<U> {
    fn form(form: Form<MissingPage>) -> Form<MissingPage> {
        form
    }

    fn table(table: Table<MissingPage>) -> Table<MissingPage> {
        table
            .columns((
                TextColumn::new(MissingPage::path)
                    .label("Address")
                    .searchable()
                    .without_search_folding()
                    .sortable()
                    .sort_collation(Collation::Binary)
                    .copyable(),
                TextColumn::new(MissingPage::hits).label("Visits").numeric(0).sortable(),
                TextColumn::new(MissingPage::linked_from)
                    .label("Linked from")
                    .placeholder("Unknown"),
                TextColumn::new(MissingPage::last_seen_at)
                    .label("Last visit")
                    .since()
                    .sortable(),
                TextColumn::new(MissingPage::first_seen_at)
                    .label("First visit")
                    .since()
                    .sortable()
                    .toggleable_hidden_by_default(),
            ))
            .tabs([
                Tab::new("missing")
                    .label("Missing")
                    .constraint(MissingPage::ignored_at, Is::Null),
                Tab::new("ignored")
                    .label("Ignored")
                    .constraint(MissingPage::ignored_at, Is::NotNull),
            ])
            .default_sort(MissingPage::hits, SortDirection::Desc)
            .search_placeholder("Search addresses")
            .empty_state_heading("No missing pages")
            .empty_state_description("An address that the website has no page at comes here once somebody asks for it.")
            .empty_state_icon(Icon::CircleCheck)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<AddRedirect<U>>()
            .add::<IgnorePage<U>>()
            .add::<ShowPageAgain<U>>()
            .add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<AddRedirects<U>>()
            .group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().description("The addresses that visitors asked for and that the website has no page at.")
    }
}

/// Where the missing pages lead from now on, and for how long.
#[derive(Clone, Input, Serialize, Deserialize)]
pub struct AddRedirectInput {
    pub to_path: String,
    pub status: RedirectStatus,
}

fn fields<M: 'static>(definition: ActionDefinition<M, AddRedirectInput>) -> ActionDefinition<M, AddRedirectInput> {
    definition
        .icon(Icon::CornerDownRight)
        .schema((
            leads_to(AddRedirectInput::to_path),
            Select::new(AddRedirectInput::status)
                .label("Type")
                .enum_options()
                .required()
                .default(RedirectStatus::Permanent)
                .helper_text("Temporary if the old address comes back."),
        ))
        .modal_submit_action_label("Add a redirect")
}

// The page leaves the list with the redirect that answers it.
async fn add(page: &MissingPage, input: &AddRedirectInput) -> laravel::Result<()> {
    rules::check(None, &page.path, &input.to_path, &Settings::current().await).await?;
    if Redirect::query()
        .filter(Redirect::from_path.eq(&page.path))
        .exists()
        .await?
    {
        return Err(InvalidInput::new()
            .with("to_path", lang::get!("This address has a redirect already."))
            .into());
    }
    let redirect = create!(Redirect {
        from_path: page.path.as_str(),
        to_path: input.to_path.as_str(),
        status: input.status,
    })
    .await?;
    redirect.settle().await
}

/// Leads a missing page to another address.
#[derive(Action)]
pub struct AddRedirect<U>(PhantomData<fn() -> U>);

impl<U: RedirectsUser> Action for AddRedirect<U> {
    type Model = MissingPage;
    type User = U;
    type Input = AddRedirectInput;

    fn definition(
        definition: ActionDefinition<MissingPage, AddRedirectInput>,
    ) -> ActionDefinition<MissingPage, AddRedirectInput> {
        fields(definition.label("Add a redirect")).modal_heading("Add a redirect")
    }

    async fn authorize(user: &U, _page: &MissingPage) -> laravel::Result<Access> {
        Ok(RedirectPolicy::create(user))
    }

    async fn handle(page: &mut MissingPage, _user: &U, input: AddRedirectInput) -> laravel::Result<ActionResult> {
        add(page, &input).await?;
        Ok(ActionResult::success(lang::get!(
            ":path leads to :to",
            path = page.path,
            to = input.to_path
        )))
    }
}

/// Leads the selected missing pages to one address.
#[derive(Action)]
pub struct AddRedirects<U>(PhantomData<fn() -> U>);

impl<U: RedirectsUser> BulkAction for AddRedirects<U> {
    type Model = MissingPage;
    type User = U;
    type Input = AddRedirectInput;

    fn definition(
        definition: ActionDefinition<MissingPage, AddRedirectInput>,
    ) -> ActionDefinition<MissingPage, AddRedirectInput> {
        fields(definition.label("Add redirects"))
            .modal_heading("Add redirects")
            .modal_description("Every selected address leads to the same one.")
    }

    async fn authorize(user: &U, _page: &MissingPage) -> laravel::Result<Access> {
        Ok(RedirectPolicy::create(user))
    }

    async fn handle(page: &mut MissingPage, _user: &U, input: &AddRedirectInput) -> laravel::Result<()> {
        add(page, input)
            .await
            .map_err(|error| match error.downcast_ref::<InvalidInput>() {
                Some(invalid) => {
                    let message = invalid.errors().values().flatten().next().cloned();
                    Fail(message.unwrap_or_default()).into()
                }
                None => error,
            })
    }
}

/// Hides a missing page that no redirect should answer, such as a scanner's, in a tab of its own.
#[derive(Action)]
pub struct IgnorePage<U>(PhantomData<fn() -> U>);

impl<U: RedirectsUser> Action for IgnorePage<U> {
    type Model = MissingPage;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<MissingPage, ()>) -> ActionDefinition<MissingPage, ()> {
        definition
            .label("Ignore")
            .icon(Icon::EyeOff)
            .visible_with(|page: &MissingPage| page.ignored_at.is_none())
    }

    async fn authorize(user: &U, page: &MissingPage) -> laravel::Result<Access> {
        Ok(MissingPagePolicy::update(user, page))
    }

    async fn handle(page: &mut MissingPage, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        update!(page {
            ignored_at: laravel::now()
        })
        .await?;
        Ok(ActionResult::success(lang::get!("The page is ignored.")))
    }
}

/// Puts an ignored page back among the missing ones.
#[derive(Action)]
pub struct ShowPageAgain<U>(PhantomData<fn() -> U>);

impl<U: RedirectsUser> Action for ShowPageAgain<U> {
    type Model = MissingPage;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<MissingPage, ()>) -> ActionDefinition<MissingPage, ()> {
        definition
            .label("Stop ignoring")
            .icon(Icon::Eye)
            .visible_with(|page: &MissingPage| page.ignored_at.is_some())
    }

    async fn authorize(user: &U, page: &MissingPage) -> laravel::Result<Access> {
        Ok(MissingPagePolicy::update(user, page))
    }

    async fn handle(page: &mut MissingPage, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        update!(page { ignored_at: None }).await?;
        Ok(ActionResult::success(lang::get!("The page is back in the list.")))
    }
}
