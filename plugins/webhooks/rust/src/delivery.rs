use std::marker::PhantomData;
use std::sync::Arc;

use halogen::action::{Actions, BulkActions, Fail, ViewAction};
use halogen::ai::AiAccess;
use halogen::entries::{CodeEntry, Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::form::Form;
use halogen::schema::Language;
use halogen::table::{DateFilter, SelectFilter, SortDirection, Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, HasColor, HasLabel, HasOptions, Icon, Placement};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::lang;
use laravel::model::{BelongsTo, HasMany, create, model, update};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use spatie_laravel_webhook_server::{LaravelDispatcher, WebhookCall};

use crate::endpoint::Endpoint;
use crate::event::PING;
use crate::job::CallWebhook;
use crate::{WebhookCallPolicy, Webhooks, WebhooksUser, settings};

/// What happened to a delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, HasLabel, HasColor)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    /// It waits for its first try or for the next one.
    #[label("Pending")]
    #[color(Info)]
    Pending,
    #[label("Delivered")]
    #[color(Success)]
    Delivered,
    /// Its last try failed.
    #[label("Failed")]
    #[color(Danger)]
    Failed,
}

/// An event that was sent to a webhook, with its body as it was signed.
#[model(table = "halogen_webhook_deliveries")]
pub struct Delivery {
    /// What the `Webhook-Id` header holds.
    pub id: Uuid,
    pub endpoint_id: i64,
    pub event: String,
    #[serde(serialize_with = "as_json")]
    pub payload: String,
    pub status: DeliveryStatus,
    #[default]
    pub attempts: i64,
    pub response_status: Option<i32>,
    pub created_at: Timestamp,
    pub finished_at: Option<Timestamp>,

    #[belongs_to]
    pub endpoint: BelongsTo<Endpoint>,

    #[has_many]
    pub tries: HasMany<DeliveryAttempt>,
}

/// One try of a delivery, with the start of the answer.
#[model(table = "halogen_webhook_attempts")]
pub struct DeliveryAttempt {
    pub id: i64,
    pub delivery_id: Uuid,
    pub number: i64,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    pub duration_ms: i64,
    pub created_at: Timestamp,
}

// The page indents the JSON, which the column keeps as the bytes that were signed.
fn as_json<S: Serializer>(payload: &str, serializer: S) -> Result<S::Ok, S::Error> {
    match serde_json::from_str::<Value>(payload) {
        Ok(value) => value.serialize(serializer),
        Err(_) => payload.serialize(serializer),
    }
}

pub(crate) async fn store(endpoint: &Endpoint, event: &str, body: &str) -> laravel::Result<Delivery> {
    create!(Delivery {
        endpoint_id: endpoint.id,
        event,
        payload: body,
        status: DeliveryStatus::Pending,
        created_at: laravel::now(),
    })
    .await
}

/// How a delivery is called.
#[derive(Clone, Copy)]
pub(crate) struct Calls {
    pub(crate) tries: u32,
    /// Whether a user asked for it, who may send to a webhook that is off.
    pub(crate) is_asked: bool,
}

/// Signs the delivery's body for the webhook as it is.
pub(crate) fn call_of(endpoint: &Endpoint, delivery: &Delivery, calls: Calls) -> WebhookCall {
    WebhookCall::create()
        .url(endpoint.url.as_str())
        .use_http_verb("POST")
        .with_header("Content-Type", "application/json")
        .send_raw_body(delivery.payload.as_bytes())
        .use_secret(endpoint.secret.as_bytes())
        .uuid(delivery.id.to_string())
        .meta(json!({ "event": delivery.event, "is_asked": calls.is_asked }))
        .maximum_tries(calls.tries)
        .use_job(Arc::new(LaravelDispatcher::new(CallWebhook::new)))
}

/// Queues the delivery's call. One that the queue refuses gets the outcome `refused`, since no call is on its way.
pub(crate) async fn queue(
    endpoint: &Endpoint,
    delivery: &Delivery,
    calls: Calls,
    refused: (DeliveryStatus, Option<Timestamp>),
) -> laravel::Result<()> {
    let queued = call_of(endpoint, delivery, calls).dispatch().await;
    if queued.is_err()
        && let Err(error) = settle(delivery.id, refused).await
    {
        laravel::report(error);
    }
    queued
}

/// The outcome of a delivery that is over without a call.
pub(crate) fn unsent() -> (DeliveryStatus, Option<Timestamp>) {
    (DeliveryStatus::Failed, Some(laravel::now().timestamp()))
}

/// Ends a delivery that waits for a call. The outcome of one that was called stands.
pub(crate) async fn settle(
    id: Uuid,
    (status, finished_at): (DeliveryStatus, Option<Timestamp>),
) -> laravel::Result<()> {
    update!(Delivery::query().filter(Delivery::id.eq(id) & Delivery::status.eq(DeliveryStatus::Pending)) {
        status,
        finished_at,
    })
    .await?;
    Ok(())
}

async fn send_again(delivery: &mut Delivery) -> laravel::Result<()> {
    let endpoint = Endpoint::find(delivery.endpoint_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("the delivery's webhook is gone"))?;
    let tries = settings::of(endpoint.tenant.as_deref()).await?.tries;
    let before = (delivery.status, delivery.finished_at);
    update!(delivery {
        status: DeliveryStatus::Pending,
        finished_at: None,
    })
    .await?;
    queue(&endpoint, delivery, Calls { tries, is_asked: true }, before).await
}

fn event_label(delivery: &Delivery) -> Option<String> {
    halogen::plugin_now::<Webhooks>()?.label_of(&delivery.event)
}

fn event_filter<U: WebhooksUser>() -> SelectFilter<Delivery, String> {
    SelectFilter::new(Delivery::event)
        .label("Event")
        .options_with(|_user: U| async {
            let webhooks = halogen::plugin::<Webhooks>().await?;
            let names = webhooks.events.iter().map(|event| event.name).chain([PING]);
            Ok(names
                .filter_map(|name| Some((name, webhooks.label_of(name)?)))
                .collect::<Vec<_>>())
        })
}

#[halogen::resource(
    model = Delivery,
    slug = "webhook-deliveries",
    policy = WebhookCallPolicy,
    configuration = Placement,
    model_label = "delivery",
    plural_model_label = "deliveries",
    navigation_label = "Deliveries",
    navigation_icon = Icon::Send,
    navigation_sort = 8,
    without_create_page,
    without_edit_page,
    without_tenant_scope
)]
impl<U: WebhooksUser> halogen::ResourceHooks for DeliveryResource<U> {
    fn query(query: Builder<Delivery>, _user: Option<&U>, _: &Placement) -> Builder<Delivery> {
        query.has_where(Delivery::endpoint, Endpoint::of(halogen::tenancy::id().as_deref()))
    }

    fn record_title(delivery: &Delivery) -> String {
        event_label(delivery).unwrap_or_else(|| delivery.event.clone())
    }

    // What a call carries is a customer's as often as not, so no model reads it.
    fn ai() -> AiAccess<Self> {
        AiAccess::none()
    }

    fn form(form: Form<Delivery>) -> Form<Delivery> {
        form
    }

    fn table(table: Table<Delivery>) -> Table<Delivery> {
        table
            .columns((
                TextColumn::new(Delivery::event)
                    .label("Event")
                    .description_with(event_label),
                TextColumn::relationship(Delivery::endpoint, Endpoint::name).label("Webhook"),
                TextColumn::new(Delivery::status)
                    .label("Status")
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::new(Delivery::response_status)
                    .label("Answer")
                    .placeholder("None"),
                TextColumn::new(Delivery::attempts).label("Attempts"),
                TextColumn::new(Delivery::created_at)
                    .label("Time")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .filters((
                SelectFilter::relationship(Delivery::endpoint, Endpoint::name).label("Webhook"),
                event_filter::<U>(),
                SelectFilter::new(Delivery::status).label("Status").enum_options(),
                DateFilter::new(Delivery::created_at).label("Time"),
            ))
            .search_with(|query: Builder<Delivery>, _user: &U, search: &str| {
                query.filter(Delivery::id.eq(search.trim().parse::<Uuid>().unwrap_or_default()))
            })
            .search_placeholder("Search by delivery ID")
            .default_sort(Delivery::created_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading("No deliveries")
            .empty_state_description("An event that a webhook asked for shows here once it happens.")
            .empty_state_icon(Icon::Send)
            .paginated([25, 50, 100])
    }

    fn infolist(infolist: Infolist<Delivery>) -> Infolist<Delivery> {
        infolist.components((
            TextEntry::new(Delivery::event).label("Event"),
            TextEntry::relationship(Delivery::endpoint, Endpoint::name).label("Webhook"),
            TextEntry::new(Delivery::status)
                .label("Status")
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::new(Delivery::created_at).label("Time").date_time(),
            TextEntry::new(Delivery::id).label("Delivery ID").copyable(),
            CodeEntry::new(Delivery::payload)
                .label("Sent")
                .language(Language::Json)
                .copyable()
                .column_span_full(),
            RepeatableEntry::relationship(Delivery::tries)
                .label("Attempts")
                .placeholder("None yet")
                .schema((
                    TextEntry::new(DeliveryAttempt::number),
                    TextEntry::new(DeliveryAttempt::created_at).date_time(),
                    TextEntry::new(DeliveryAttempt::duration_ms).suffix(" ms"),
                    TextEntry::new(DeliveryAttempt::response_status).placeholder("None"),
                    TextEntry::new(DeliveryAttempt::error).placeholder("None"),
                    TextEntry::new(DeliveryAttempt::response_body).placeholder("Empty"),
                ))
                .table([
                    TableColumn::new("Attempt"),
                    TableColumn::new("Time"),
                    TableColumn::new("Duration"),
                    TableColumn::new("Answer"),
                    TableColumn::new("Error"),
                    TableColumn::new("Start of the answer"),
                ])
                .column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<SendAgain<U>>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<SendAgain<U>>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<SendSelectedAgain<U>>()
    }
}

#[halogen::relation_manager(relationship = Endpoint::deliveries, title = "Deliveries")]
impl<U: WebhooksUser> halogen::RelationManagerHooks for DeliveriesRelationManager<U> {
    fn form(form: Form<Delivery>) -> Form<Delivery> {
        form
    }

    fn table(table: Table<Delivery>) -> Table<Delivery> {
        table
            .columns((
                TextColumn::new(Delivery::event)
                    .label("Event")
                    .description_with(event_label),
                TextColumn::new(Delivery::status)
                    .label("Status")
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::new(Delivery::response_status)
                    .label("Answer")
                    .placeholder("None"),
                TextColumn::new(Delivery::attempts).label("Attempts"),
                TextColumn::new(Delivery::created_at)
                    .label("Time")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .filters((SelectFilter::new(Delivery::status).label("Status").enum_options(),))
            .record_url_with(|delivery: &Delivery| halogen::plugin_now::<Webhooks>()?.delivery_url(&delivery.id))
            .default_sort(Delivery::created_at, SortDirection::Desc)
            .poll(10.seconds())
            .empty_state_heading("No deliveries")
            .empty_state_description("Send a test, or wait for one of its events.")
            .empty_state_icon(Icon::Send)
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<SendAgain<U>>()
    }
}

/// Sends a delivery again, with the same body and the same ID.
#[derive(Action)]
pub struct SendAgain<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> Action for SendAgain<U> {
    type Model = Delivery;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Delivery, ()>) -> ActionDefinition<Delivery, ()> {
        definition
            .label("Send again")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("The body and the ID stay the same, so the receiver can tell that it has seen it.")
            // In a transaction, Laravel queues the call after the commit, too late to say that it couldn't.
            .without_database_transactions()
    }

    async fn authorize(user: &U, _delivery: &Delivery) -> laravel::Result<Access> {
        Ok(WebhookCallPolicy::manage(user))
    }

    async fn handle(delivery: &mut Delivery, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(match send_again(delivery).await {
            Ok(()) => ActionResult::success(lang::get!("It is on its way again.")),
            Err(error) => {
                laravel::report(error);
                ActionResult::danger(lang::get!("It wasn't queued. The log has the error."))
            }
        })
    }
}

/// Sends the selected deliveries again, as after a receiver was down.
#[derive(Action)]
pub struct SendSelectedAgain<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> BulkAction for SendSelectedAgain<U> {
    type Model = Delivery;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<Delivery, ()>) -> ActionDefinition<Delivery, ()> {
        definition
            .label("Send again")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("Each body and its ID stay the same, so the receiver can tell what it has seen.")
            .without_database_transactions()
    }

    async fn authorize(user: &U, _delivery: &Delivery) -> laravel::Result<Access> {
        Ok(WebhookCallPolicy::manage(user))
    }

    async fn handle(delivery: &mut Delivery, _user: &U, _input: &()) -> laravel::Result<()> {
        send_again(delivery).await.map_err(|error| {
            laravel::report(error);
            Fail(lang::get!("It wasn't queued. The log has the error.")).into()
        })
    }
}
