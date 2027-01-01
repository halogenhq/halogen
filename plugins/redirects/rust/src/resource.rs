use std::collections::BTreeMap;

use halogen::action::{
    Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ResourceAction,
};
use halogen::ai::AiAccess;
use halogen::form::{Form, FormData, Select, TextInput};
use halogen::table::{Collation, Is, SortDirection, Tab, Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, Input, Notification, Placement, Status};
use laravel::auth::Access;
use laravel::lang;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::rules::{self, Lead};
use crate::{Redirect, RedirectPolicy, RedirectStatus, RedirectsUser, Settings, paths};

/// The website's redirects: those that renamed records keep, and those added by hand.
#[halogen::resource(
    model = Redirect,
    policy = RedirectPolicy,
    without_tenant_scope,
    model_label = "redirect",
    plural_model_label = "redirects",
    navigation_label = "Redirects",
    navigation_icon = Icon::ArrowRightLeft,
    record_title_attribute = Redirect::from_path,
    configuration = Placement
)]
impl<U: RedirectsUser> halogen::ResourceHooks for RedirectResource<U> {
    fn form(form: Form<Redirect>) -> Form<Redirect> {
        form.components((
            TextInput::new(Redirect::from_path)
                .label("From")
                .prefix_icon(Icon::Link)
                .placeholder("/an-old-address")
                .required()
                .max_length(paths::LONGEST)
                .unique()
                // A pasted address is kept as a visitor's is looked up, by its path.
                .dehydrate_state_with(|link| match link {
                    Value::String(link) if !link.trim().is_empty() => Value::String(paths::path_of(&link)),
                    other => other,
                })
                .helper_text("End it in /* for a whole section, as in /blog/*."),
            leads_to(Redirect::to_path),
            Select::new(Redirect::status)
                .label("Type")
                .enum_options()
                .required()
                .default(RedirectStatus::Permanent)
                .helper_text("Temporary if the old address comes back."),
        ))
    }

    /// Newest first, which puts the last renames on top. A path tells case and accents apart, so the addresses are
    /// searched and sorted as written.
    fn table(table: Table<Redirect>) -> Table<Redirect> {
        table
            .columns((
                TextColumn::new(Redirect::from_path)
                    .label("From")
                    .searchable()
                    .without_search_folding()
                    .sortable()
                    .sort_collation(Collation::Binary)
                    .copyable(),
                TextColumn::new(Redirect::to_path)
                    .label("Leads to")
                    .searchable()
                    .without_search_folding(),
                TextColumn::new(Redirect::status)
                    .label("Type")
                    .badge()
                    .enum_labels()
                    .colors([(RedirectStatus::Temporary, Color::Warning)]),
                TextColumn::new(Redirect::hits).label("Visits").numeric(0).sortable(),
                TextColumn::new(Redirect::last_hit_at)
                    .label("Last visit")
                    .since()
                    .placeholder("None yet")
                    .sortable(),
                TextColumn::new(Redirect::created_at)
                    .label("Added")
                    .since()
                    .sortable()
                    .toggleable_hidden_by_default(),
            ))
            .tabs([
                Tab::new("all").label("All"),
                Tab::new("renames")
                    .label("Kept from renames")
                    .constraint(Redirect::owner_type, Is::NotNull),
                Tab::new("by_hand")
                    .label("Added by hand")
                    .constraint(Redirect::owner_type, Is::Null),
            ])
            .default_sort(Redirect::created_at, SortDirection::Desc)
            .search_placeholder("Search both addresses")
            .empty_state_heading("No redirects")
            .empty_state_description("A renamed record keeps its old address here.")
            .empty_state_icon(Icon::ArrowRightLeft)
    }

    fn index_header_actions(actions: Actions<Self>, _: &Placement) -> Actions<Self> {
        actions.add_resource_action::<CheckLink>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }

    async fn mutate_before_create(data: &mut FormData<Redirect>, _input: &(), _user: &U) -> laravel::Result<()> {
        check(None, data).await
    }

    async fn mutate_before_save(
        data: &mut FormData<Redirect>,
        redirect: &Redirect,
        _input: &(),
        _user: &U,
    ) -> laravel::Result<()> {
        check(Some(redirect), data).await
    }

    async fn after_create(redirect: &Redirect, _input: &(), _user: &U) -> laravel::Result<()> {
        redirect.settle().await
    }

    async fn after_save(redirect: &Redirect, _input: &(), _user: &U) -> laravel::Result<()> {
        redirect.settle().await
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
            .description("The website's old addresses and where each leads.")
            .create()
            .update()
            .delete()
    }
}

/// The field of the address that a redirect leads to, in the form and in a missing page's modal.
pub(crate) fn leads_to<M: 'static, C: halogen::ModelColumn<M, Value = String>>(column: C) -> TextInput<M, String> {
    TextInput::new(column)
        .label("Leads to")
        .placeholder("/the-page-that-answers-it")
        .required()
        .max_length(2048)
}

async fn check(redirect: Option<&Redirect>, data: &FormData<Redirect>) -> laravel::Result<()> {
    // A write over the API may leave a field out.
    let from = data
        .get(Redirect::from_path)
        .or_else(|| redirect.map(|redirect| redirect.from_path.clone()));
    let to = data
        .get(Redirect::to_path)
        .or_else(|| redirect.map(|redirect| redirect.to_path.clone()));
    let (Some(from), Some(to)) = (from, to) else {
        return Ok(());
    };
    rules::check(
        redirect.map(|redirect| redirect.id),
        &from,
        &to,
        &Settings::current().await,
    )
    .await
}

/// The title of the record that kept each of the redirects whose keys are `keys`, or its kind and key for a user who
/// may not view it.
pub(crate) async fn owners<U: RedirectsUser>(
    _slug: &str,
    keys: &[String],
    user: Option<&U>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let Some(user) = user else {
        return Ok(BTreeMap::new());
    };
    let ids: Vec<i64> = keys.iter().filter_map(|key| key.parse().ok()).collect();
    let redirects = Redirect::query().filter(Redirect::id.is_in(ids)).get().await?;
    let mut kept: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for redirect in redirects {
        if let (Some(kind), Some(key)) = (redirect.owner_type, redirect.owner_id) {
            kept.entry(kind).or_default().push((redirect.id.to_string(), key));
        }
    }
    let mut owners = BTreeMap::new();
    for (kind, kept) in kept {
        let keys: Vec<Value> = kept.iter().map(|(_, key)| key_of(key)).collect();
        let links = halogen::record_links(user, &kind, &keys).await?;
        for ((redirect, key), link) in kept.into_iter().zip(links) {
            let owner = link.map_or_else(|| format!("{kind} {key}"), |link| link.title);
            owners.insert(redirect, Value::String(owner));
        }
    }
    Ok(owners)
}

// A database such as PostgreSQL compares a number with nothing else.
fn key_of(key: &str) -> Value {
    key.parse::<i64>()
        .map_or_else(|_| Value::String(key.to_owned()), Value::from)
}

/// Says where an address of the website leads, for whoever answers a visitor whose link no longer works. The address
/// may be pasted whole.
#[derive(Action)]
pub struct CheckLink;

#[derive(Input, Serialize, Deserialize)]
pub struct CheckLinkInput {
    pub link: String,
}

impl<U: RedirectsUser> ResourceAction<RedirectResource<U>> for CheckLink {
    type Input = CheckLinkInput;

    fn definition(definition: ActionDefinition<(), CheckLinkInput>) -> ActionDefinition<(), CheckLinkInput> {
        definition
            .label("Check a link")
            .icon(Icon::SearchCheck)
            .schema((TextInput::new(CheckLinkInput::link)
                .label("Link")
                .placeholder("https://example.com/an-old-address")
                .required()
                .max_length(2048),))
            .modal_heading("Check a link")
            .modal_submit_action_label("Check")
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(RedirectPolicy::view_any(user))
    }

    async fn handle(_user: &U, input: CheckLinkInput) -> laravel::Result<ActionResult> {
        let path = paths::path_of(&input.link);
        Ok(match rules::lead(&path, &Settings::current().await).await? {
            Lead::To { address, status, .. } => ActionResult::success(lang::get!(
                ":path leads to :to, with a :code",
                path = path,
                to = address,
                code = status.code()
            )),
            Lead::Nowhere => ActionResult::notify(
                Notification::new(lang::get!(":path has no redirect", path = path)).status(Status::Info),
            ),
            Lead::Broken => ActionResult::danger(lang::get!(
                ":path has a redirect that leads back to itself",
                path = path
            )),
        })
    }
}
