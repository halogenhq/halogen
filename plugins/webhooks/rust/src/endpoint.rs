use std::marker::PhantomData;

use halogen::action::{Actions, DeleteAction, EditAction, ViewAction, changed};
use halogen::entries::{Infolist, TextEntry};
use halogen::events::ActionChange;
use halogen::form::{
    Change, CheckboxList, Form, FormData, Offer, Operation, Read, RelatedOption, RelatedOptions, RelatedValue, Save,
    TextInput, Toggle,
};
use halogen::public_network::{self, AddressError};
use halogen::relation_manager::RelationManagers;
use halogen::schema::PageHeading;
use halogen::table::{SortDirection, Table, TernaryFilter, TextColumn};
use halogen::{
    Action, ActionDefinition, ActionResult, Badge, Color, HasColor, HasLabel, HasOptions, Icon, Notification,
    Placement, ResourcePage, Status,
};
use laravel::auth::Access;
use laravel::crypt::Encrypted;
use laravel::db::{Builder, Condition, Json};
use laravel::lang;
use laravel::model::{HasMany, create, model, update};
use laravel::time::{Dates, Timestamp};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::delivery::{self, Calls, DeliveriesRelationManager, Delivery};
use crate::event::{self, PING};
use crate::{WebhookPolicy, Webhooks, WebhooksUser};

/// An address that receives the events that it names, for the tenant that it belongs to.
#[model(table = "halogen_webhook_endpoints")]
pub struct Endpoint {
    pub id: i64,
    /// The tenant's model and key, as `Publication:3`, or none in a panel without tenants.
    pub tenant: Option<String>,
    pub name: String,
    pub url: String,
    pub events: Json<Vec<String>>,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    #[default]
    pub is_active: bool,
    /// The deliveries in a row that failed.
    #[default]
    pub failures: i64,
    /// When the first of them failed.
    pub failing_since: Option<Timestamp>,
    /// When the plugin turned the webhook off, or none when a user did.
    pub disabled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub deliveries: HasMany<Delivery>,
}

/// Whether a webhook is sent to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, HasLabel, HasColor)]
#[serde(rename_all = "snake_case")]
pub enum EndpointStatus {
    #[label("On")]
    #[color(Success)]
    On,
    #[label("Off")]
    #[color(Gray)]
    Off,
    #[label("Off after failures")]
    #[color(Danger)]
    Failing,
}

impl Endpoint {
    /// The webhooks of `tenant`, or those of no tenant.
    pub(crate) fn of(tenant: Option<&str>) -> Condition {
        match tenant {
            Some(tenant) => Self::tenant.eq(tenant),
            None => Self::tenant.is_null(),
        }
    }

    pub fn status(&self) -> EndpointStatus {
        match (self.is_active, self.disabled_at) {
            (true, _) => EndpointStatus::On,
            (false, None) => EndpointStatus::Off,
            (false, Some(_)) => EndpointStatus::Failing,
        }
    }
}

/// The events that the application declares, as the webhook's form offers them.
struct EndpointEvents;

impl RelatedValue<Endpoint> for EndpointEvents {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(&self, endpoints: &[&Endpoint], _read: &Read) -> laravel::Result<Vec<Vec<String>>> {
        Ok(endpoints.iter().map(|endpoint| endpoint.events.to_vec()).collect())
    }

    async fn options(&self, endpoint: Option<&Endpoint>, _offer: &Offer<'_>) -> laravel::Result<RelatedOptions> {
        let webhooks = halogen::plugin::<Webhooks>().await?;
        let declared = webhooks
            .events
            .iter()
            .map(|event| RelatedOption::new(event.name, (event.label)().text()).description(event.name));
        // An event that the application no longer declares stays listed while the webhook holds it.
        let gone = endpoint
            .into_iter()
            .flat_map(|endpoint| endpoint.events.iter())
            .filter(|name| !webhooks.declares(name))
            .map(|name| RelatedOption::new(name, name));
        Ok(RelatedOptions::new().options(declared.chain(gone)))
    }

    async fn save(&self, endpoint: &Endpoint, value: Vec<String>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        if *endpoint.events == value {
            return Ok(None);
        }
        update!(Endpoint::query().filter(Endpoint::id.eq(endpoint.id)) { events: &value }).await?;
        Ok(Some(Change::new(&*endpoint.events, &value)?))
    }
}

async fn check_url(data: &FormData<Endpoint>) -> laravel::Result<()> {
    let url = data.get(Endpoint::url).unwrap_or_default();
    let webhooks = halogen::plugin::<Webhooks>().await?;
    let Err(problem) = public_network::check(&url, &webhooks.private_hosts) else {
        return Ok(());
    };
    let message = match problem {
        AddressError::NotHttps => lang::get!("The address must start with https://."),
        AddressError::UserInfo => lang::get!("The address can't hold a user name or a password."),
        AddressError::NotPublic => lang::get!("The address is a private one. Your application can allow its host."),
        _ => lang::get!("The address isn't a valid URL."),
    };
    Err(InvalidInput::new().with("url", message).into())
}

#[halogen::resource(
    model = Endpoint,
    slug = "webhooks",
    policy = WebhookPolicy,
    configuration = Placement,
    model_label = "webhook",
    plural_model_label = "webhooks",
    navigation_label = "Webhooks",
    record_title_attribute = Endpoint::name,
    navigation_icon = Icon::Webhook,
    navigation_sort = 7,
    without_tenant_scope
)]
impl<U: WebhooksUser> halogen::ResourceHooks for EndpointResource<U> {
    fn query(query: Builder<Endpoint>, _user: Option<&U>, _: &Placement) -> Builder<Endpoint> {
        query.filter(Endpoint::of(halogen::tenancy::id().as_deref()))
    }

    fn form(form: Form<Endpoint>) -> Form<Endpoint> {
        form.components((
            TextInput::new(Endpoint::name).label("Name").required().max_length(255),
            TextInput::new(Endpoint::url)
                .label("Address")
                .url()
                .required()
                .max_length(2048)
                .placeholder("https://example.com/webhooks"),
            CheckboxList::related("event_names", EndpointEvents)
                .label("Events")
                .required()
                .bulk_toggleable()
                .column_span_full(),
            Toggle::new(Endpoint::is_active)
                .label("On")
                .default(true)
                .helper_text("While it's off, its events aren't kept and aren't sent later."),
        ))
    }

    fn table(table: Table<Endpoint>) -> Table<Endpoint> {
        table
            .columns((
                TextColumn::new(Endpoint::name).label("Name").searchable().sortable(),
                TextColumn::new(Endpoint::url).label("Address").searchable(),
                TextColumn::new(Endpoint::events)
                    .label("Events")
                    .badge()
                    .list()
                    .limit_list(3),
                TextColumn::computed("status", Endpoint::status)
                    .label("Status")
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::max(Endpoint::deliveries, Delivery::created_at)
                    .label("Last delivery")
                    .since()
                    .placeholder("None yet"),
            ))
            .filters((TernaryFilter::new(Endpoint::is_active).label("On"),))
            .default_sort(Endpoint::name, SortDirection::Asc)
            .empty_state_heading("No webhooks")
            .empty_state_description("Add one to tell another system when something happens here.")
            .empty_state_icon(Icon::Webhook)
    }

    fn infolist(infolist: Infolist<Endpoint>) -> Infolist<Endpoint> {
        infolist.components((
            TextEntry::new(Endpoint::name).label("Name"),
            TextEntry::new(Endpoint::url).label("Address").copyable(),
            TextEntry::computed("status", Endpoint::status)
                .label("Status")
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::new(Endpoint::events).label("Events").badge(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<EditAction>().add::<DeleteAction>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<SendPing<U>>()
            .add::<ShowSecret<U>>()
            .add::<ChangeSecret<U>>()
            .add::<EditAction>()
            .add::<DeleteAction>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<DeliveriesRelationManager<U>>()
    }

    async fn navigation_badge(_user: &U, _: &()) -> laravel::Result<Option<Badge>> {
        let count = Endpoint::query()
            .filter(
                Endpoint::of(halogen::tenancy::id().as_deref())
                    & Endpoint::is_active.eq(false)
                    & Endpoint::disabled_at.is_not_null(),
            )
            .count()
            .await?;
        Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
    }

    async fn record_heading(
        operation: Operation,
        endpoint: &Endpoint,
        _user: &U,
        _: &Placement,
    ) -> laravel::Result<PageHeading> {
        let subheading = match endpoint.disabled_at {
            Some(disabled_at) if operation == Operation::View && endpoint.status() == EndpointStatus::Failing => {
                Some(lang::get!(
                    "Turned off :when, after :count deliveries in a row failed. Its events aren't kept while it's off.",
                    when = disabled_at.for_humans(),
                    count = endpoint.failures
                ))
            }
            _ => None,
        };
        Ok(PageHeading {
            subheading,
            ..PageHeading::default()
        })
    }

    async fn mutate_before_create(data: &mut FormData<Endpoint>, _input: &(), _user: &U) -> laravel::Result<()> {
        check_url(data).await
    }

    async fn mutate_before_save(
        data: &mut FormData<Endpoint>,
        _endpoint: &Endpoint,
        _input: &(),
        _user: &U,
    ) -> laravel::Result<()> {
        check_url(data).await
    }

    async fn create_record(data: FormData<Endpoint>, _input: &(), _user: &U) -> laravel::Result<Endpoint> {
        create!(Endpoint {
            tenant: halogen::tenancy::id(),
            name: data.get(Endpoint::name).unwrap_or_default(),
            url: data.get(Endpoint::url).unwrap_or_default(),
            events: Vec::<String>::new(),
            secret: new_secret(),
            is_active: data.get(Endpoint::is_active).unwrap_or(true),
        })
        .await
    }

    // Who turns it on again starts its count of failures afresh.
    async fn after_save(endpoint: &Endpoint, _input: &(), _user: &U) -> laravel::Result<()> {
        if endpoint.is_active && endpoint.disabled_at.is_some() {
            update!(Endpoint::query().filter(Endpoint::id.eq(endpoint.id)) {
                failures: 0,
                failing_since: None,
                disabled_at: None,
            })
            .await?;
        }
        Ok(())
    }

    fn create_page_redirect(endpoint: &Endpoint) -> ResourcePage<'_, i64> {
        ResourcePage::View(&endpoint.id)
    }
}

fn new_secret() -> String {
    laravel::str::random(40)
}

fn secret_toast(endpoint: &Endpoint, secret: &str) -> ActionResult {
    ActionResult::success(
        Notification::new(lang::get!("The secret of :name", name = endpoint.name))
            .status(Status::Info)
            .body(secret)
            .persistent(),
    )
}

/// Shows the secret that signs what is sent, once the user confirms their password.
#[derive(Action)]
pub struct ShowSecret<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> Action for ShowSecret<U> {
    type Model = Endpoint;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Endpoint, ()>) -> ActionDefinition<Endpoint, ()> {
        definition
            .label("Show secret")
            .icon(Icon::Key)
            .requires_password_confirmation()
    }

    async fn authorize(user: &U, endpoint: &Endpoint) -> laravel::Result<Access> {
        Ok(WebhookPolicy::update(user, endpoint))
    }

    // A modal's values load before the user confirms the password, so the toast holds the secret.
    async fn handle(endpoint: &mut Endpoint, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(secret_toast(endpoint, &endpoint.secret))
    }
}

/// Gives the webhook another secret and shows it.
#[derive(Action)]
pub struct ChangeSecret<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> Action for ChangeSecret<U> {
    type Model = Endpoint;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Endpoint, ()>) -> ActionDefinition<Endpoint, ()> {
        definition
            .label("Change secret")
            .icon(Icon::RefreshCw)
            .destructive()
            .requires_confirmation()
            .requires_password_confirmation()
            .modal_description("The receiver refuses what is sent until it has the secret that you get here.")
    }

    async fn authorize(user: &U, endpoint: &Endpoint) -> laravel::Result<Access> {
        Ok(WebhookPolicy::update(user, endpoint))
    }

    async fn handle(endpoint: &mut Endpoint, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let secret = new_secret();
        let old = endpoint.secret.to_string();
        update!(endpoint { secret: &secret }).await?;
        changed(ActionChange::new("secret", "Secret", old, secret.clone()).secret())?;
        Ok(secret_toast(endpoint, &secret))
    }
}

/// Sends a `ping` to the webhook, on or off.
#[derive(Action)]
pub struct SendPing<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> Action for SendPing<U> {
    type Model = Endpoint;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Endpoint, ()>) -> ActionDefinition<Endpoint, ()> {
        definition
            .label("Send test")
            .icon(Icon::Send)
            // In a transaction, Laravel queues the call after the commit, too late to say that it couldn't.
            .without_database_transactions()
    }

    async fn authorize(user: &U, endpoint: &Endpoint) -> laravel::Result<Access> {
        Ok(WebhookPolicy::update(user, endpoint))
    }

    async fn handle(endpoint: &mut Endpoint, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let body = event::body(PING, &serde_json::json!({}))?;
        let delivery = delivery::store(endpoint, PING, &body).await?;
        let calls = Calls {
            tries: 1,
            is_asked: true,
        };
        let queued = delivery::queue(endpoint, &delivery, calls, delivery::unsent()).await;
        Ok(match queued {
            Ok(()) => ActionResult::success(lang::get!("The test is on its way. Its answer shows below.")),
            Err(error) => {
                laravel::report(error);
                ActionResult::danger(lang::get!("The test wasn't queued. The log has the error."))
            }
        })
    }
}
