use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use halogen::action::{Actions, BulkActions, Fail, Skip, ViewAction};
use halogen::ai::AiAccess;
use halogen::cluster::ClusterInfo;
use halogen::entries::{CodeEntry, Infolist, KeyValueEntry, TextEntry};
use halogen::i18n::Label;
use halogen::schema::Language;
use halogen::store::{Capability, RecordStore};
use halogen::table::{SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::{
    Action, ActionDefinition, ActionResult, BulkAction, HasColor, HasLabel, HasOptions, Icon, Placement,
    ResourceConfiguration,
};
use laravel::auth::Access;
use laravel::db::{self, Condition, Json, col};
use laravel::lang;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_laravel_webhook_client::{ProcessWebhookJob, WebhookCall, WebhookCallModel, WebhookProcessor};

use crate::{WebhookCallPolicy, Webhooks, WebhooksUser};

const TABLE: &str = "webhook_calls";

type Process = dyn Fn(WebhookCall) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>> + Send + Sync;

/// A system whose calls the application receives through Spatie's webhook client.
#[derive(Clone)]
pub struct Sender {
    pub(crate) name: String,
    label: Option<Label>,
    event_at: Option<String>,
    searchable_at: Vec<String>,
    process: Arc<Process>,
}

impl Sender {
    /// The sender that Spatie's configuration names `name`, whose calls `processor` processes, as the route that
    /// receives them does.
    pub fn new<M, J>(
        name: impl Into<String>,
        processor: impl Fn() -> WebhookProcessor<M, J> + Send + Sync + 'static,
    ) -> Self
    where
        M: WebhookCallModel<Call = WebhookCall> + 'static,
        J: ProcessWebhookJob<WebhookCall> + 'static,
    {
        Self {
            name: name.into(),
            label: None,
            event_at: None,
            searchable_at: Vec::new(),
            process: Arc::new(move |mut call| {
                let processor = processor();
                Box::pin(async move { Ok(processor.dispatch(&mut call).await?) })
            }),
        }
    }

    /// What the panel calls the sender, in place of its name.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Where the JSON holds the event's name, such as `type` or `data.event`.
    pub fn event_at(mut self, path: impl Into<String>) -> Self {
        self.event_at = Some(path.into());
        self
    }

    /// The places of the JSON that the list searches, such as `["email", "order.number"]`.
    pub fn searchable_at<P: Into<String>>(mut self, paths: impl IntoIterator<Item = P>) -> Self {
        self.searchable_at.extend(paths.into_iter().map(Into::into));
        self
    }

    pub(crate) fn title(&self) -> String {
        self.label.as_ref().map_or_else(|| self.name.clone(), Label::text)
    }

    pub(crate) fn is_searchable(&self) -> bool {
        !self.searchable_at.is_empty()
    }

    fn matches(&self, search: &str) -> Option<Condition> {
        self.searchable_at
            .iter()
            .map(|path| col(json_column(path)).contains(search))
            .reduce(|any, one| any | one)
            .map(|any| col("name").eq(self.name.as_str()) & any)
    }
}

fn json_column(path: &str) -> String {
    format!("payload->{}", path.replace('.', "->"))
}

fn at<'a>(payload: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(payload, |value, key| value.get(key))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, HasLabel, HasColor)]
#[serde(rename_all = "snake_case")]
pub enum ReceivedCallStatus {
    #[label("Received")]
    #[color(Success)]
    Received,
    /// Its job couldn't be queued, or said that it failed.
    #[label("Failed")]
    #[color(Danger)]
    Failed,
}

/// A call that the application received and stored.
#[derive(halogen::Row, Serialize, Clone)]
pub struct ReceivedCall {
    #[row(key)]
    pub id: String,
    /// The sender's name in Spatie's configuration.
    pub name: String,
    pub sender: String,
    /// Whether the plugin knows the sender, without which it can't process the call again.
    pub is_known: bool,
    pub event: Option<String>,
    pub status: ReceivedCallStatus,
    pub payload: Json<Value>,
    pub headers: Json<BTreeMap<String, String>>,
    pub error: Option<String>,
    pub created_at: Timestamp,
}

impl ReceivedCall {
    fn of(call: WebhookCall, webhooks: &Webhooks) -> laravel::Result<Self> {
        let sender = webhooks.sender_named(&call.name);
        let event = sender
            .and_then(|sender| at(&call.payload, sender.event_at.as_deref()?))
            .map(|event| event.as_str().map_or_else(|| event.to_string(), str::to_owned));
        let error = call.exception.map(|exception| match exception["message"].as_str() {
            Some(message) => message.to_owned(),
            None => exception.to_string(),
        });
        Ok(Self {
            id: call.id.to_string(),
            sender: sender.map_or_else(|| call.name.clone(), Sender::title),
            is_known: sender.is_some(),
            name: call.name,
            event,
            status: if error.is_some() {
                ReceivedCallStatus::Failed
            } else {
                ReceivedCallStatus::Received
            },
            payload: Json(call.payload),
            headers: Json(
                call.headers
                    .into_iter()
                    .map(|(name, values)| (name, values.join(", ")))
                    .collect(),
            ),
            error,
            // Spatie's table keeps the time as UTC text, as in `2027-01-01 08:30:00.000000`.
            created_at: format!("{}Z", call.created_at.replace(' ', "T")).parse()?,
        })
    }
}

/// Spatie's stored calls, newest first.
pub struct ReceivedCalls;

impl<U: WebhooksUser> TableSource<U> for ReceivedCalls {
    type Row = ReceivedCall;

    const SORTABLE: &'static [&'static str] = &["id", "created_at"];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["name", "status"];

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<ReceivedCall>> {
        let webhooks = halogen::plugin::<Webhooks>().await?;
        let filter = |name: &str| query.filters.get(name).and_then(|value| value.as_str());
        let mut calls = db::table(TABLE);
        if let Some(search) = &query.search {
            let places = webhooks
                .senders
                .iter()
                .filter_map(|sender| sender.matches(search))
                .reduce(|any, one| any | one);
            let Some(places) = places else {
                return Ok(SourcePage::new(Vec::new()).total(0));
            };
            calls = calls.filter(places);
        }
        if let Some(name) = filter("name") {
            calls = calls.filter(col("name").eq(name));
        }
        match filter("status") {
            Some("failed") => calls = calls.filter(col("exception").is_not_null()),
            Some("received") => calls = calls.filter(col("exception").is_null()),
            _ => {}
        }
        let total = calls.clone().count().await?;
        for (column, direction) in &query.sort {
            calls = calls.order_by(match direction {
                SortDirection::Asc => col(*column).asc(),
                SortDirection::Desc => col(*column).desc(),
            });
        }
        let calls: Vec<WebhookCall> = calls.offset(query.offset()).limit(query.per_page).get().await?;
        let calls = calls
            .into_iter()
            .map(|call| ReceivedCall::of(call, &webhooks))
            .collect::<laravel::Result<Vec<_>>>()?;
        Ok(SourcePage::new(calls).total(total))
    }
}

async fn stored(key: &str) -> laravel::Result<Option<WebhookCall>> {
    match key.parse() {
        Ok(id) => Ok(WebhookCall::find(id).await?),
        Err(_) => Ok(None),
    }
}

impl<U: WebhooksUser> RecordStore<U> for ReceivedCalls {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<ReceivedCall>> {
        let webhooks = halogen::plugin::<Webhooks>().await?;
        stored(key)
            .await?
            .map(|call| ReceivedCall::of(call, &webhooks))
            .transpose()
    }
}

/// Where the panel files the Received calls page, and whether a sender names a place that its search looks in.
#[derive(Clone, Default)]
pub struct CallsPlacement {
    pub(crate) placement: Placement,
    pub(crate) is_searchable: bool,
}

impl ResourceConfiguration for CallsPlacement {
    fn cluster(&self) -> Option<ClusterInfo> {
        // `Placement` has a builder of each name too.
        ResourceConfiguration::cluster(&self.placement)
    }

    fn navigation_group(&self) -> Option<Label> {
        ResourceConfiguration::navigation_group(&self.placement)
    }
}

#[halogen::resource(
    store = ReceivedCalls,
    slug = "received-webhooks",
    policy = WebhookCallPolicy,
    configuration = CallsPlacement,
    model_label = "received call",
    plural_model_label = "received calls",
    navigation_label = "Received calls",
    record_title_attribute = ReceivedCall::sender,
    navigation_icon = Icon::Inbox,
    navigation_sort = 9,
    without_create_page,
    without_edit_page
)]
impl<U: WebhooksUser> halogen::StoreHooks for ReceivedCallResource<U> {
    // What a call carries is a customer's as often as not, so no model reads it.
    fn ai() -> AiAccess<Self> {
        AiAccess::none()
    }

    fn table(table: Table<ReceivedCall>) -> Table<ReceivedCall> {
        table
            .columns((
                TextColumn::new(ReceivedCall::sender).label("Sender"),
                TextColumn::new(ReceivedCall::event)
                    .label("Event")
                    .placeholder("Unnamed"),
                TextColumn::new(ReceivedCall::status)
                    .label("Status")
                    .badge()
                    .enum_labels()
                    .enum_colors(),
                TextColumn::new(ReceivedCall::created_at)
                    .label("Time")
                    .since()
                    .date_time_tooltip()
                    .sortable(),
            ))
            .filters((
                SelectFilter::new(ReceivedCall::name)
                    .label("Sender")
                    .options_with(|_user: U| async {
                        let webhooks = halogen::plugin::<Webhooks>().await?;
                        Ok(webhooks
                            .senders
                            .iter()
                            .map(|sender| (sender.name.clone(), sender.title()))
                            .collect::<Vec<_>>())
                    }),
                SelectFilter::new(ReceivedCall::status).label("Status").enum_options(),
            ))
            .default_sort(ReceivedCall::created_at, SortDirection::Desc)
            .search_placeholder("Search what the calls carry")
            .empty_state_heading("No received calls")
            .empty_state_description("A call from a sender shows here as soon as your application stores it.")
            .empty_state_icon(Icon::Inbox)
            .paginated([25, 50, 100])
    }

    fn configured_table(table: Table<ReceivedCall>, configuration: &CallsPlacement) -> Table<ReceivedCall> {
        let table = Self::table(table);
        // `ReceivedCalls` looks in the senders' places. A searchable column gives the list its search.
        if configuration.is_searchable {
            table.searchable((ReceivedCall::sender,))
        } else {
            table
        }
    }

    fn infolist(infolist: Infolist<ReceivedCall>) -> Infolist<ReceivedCall> {
        infolist.components((
            TextEntry::new(ReceivedCall::sender).label("Sender"),
            TextEntry::new(ReceivedCall::event)
                .label("Event")
                .placeholder("Unnamed"),
            TextEntry::new(ReceivedCall::status)
                .label("Status")
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::new(ReceivedCall::created_at).label("Time").date_time(),
            TextEntry::new(ReceivedCall::error)
                .label("Error")
                .placeholder("None")
                .column_span_full(),
            CodeEntry::new(ReceivedCall::payload)
                .label("Received")
                .language(Language::Json)
                .copyable()
                .column_span_full(),
            KeyValueEntry::new(ReceivedCall::headers)
                .label("Headers")
                .key_label("Header")
                .value_label("Value")
                .placeholder("None are stored")
                .column_span_full(),
        ))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<ProcessAgain<U>>()
    }

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ProcessAgain<U>>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<ProcessSelectedAgain<U>>()
    }
}

enum Processed {
    Queued,
    Unknown,
    Gone,
    Refused,
}

async fn process(call: &ReceivedCall) -> laravel::Result<Processed> {
    let webhooks = halogen::plugin::<Webhooks>().await?;
    let Some(sender) = webhooks.sender_named(&call.name) else {
        return Ok(Processed::Unknown);
    };
    let Some(call) = stored(&call.id).await? else {
        return Ok(Processed::Gone);
    };
    Ok(match (sender.process)(call).await {
        Ok(()) => Processed::Queued,
        Err(error) => {
            laravel::report(error);
            Processed::Refused
        }
    })
}

/// Queues the sender's job again for a stored call.
#[derive(Action)]
pub struct ProcessAgain<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> Action for ProcessAgain<U> {
    type Model = ReceivedCall;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<ReceivedCall, ()>) -> ActionDefinition<ReceivedCall, ()> {
        definition
            .label("Process again")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("The job runs again for this call, even if it has already done its work.")
            .visible_with(|call| call.is_known)
            // In a transaction, Laravel queues the job after the commit, too late to say that it couldn't.
            .without_database_transactions()
    }

    async fn authorize(user: &U, _call: &ReceivedCall) -> laravel::Result<Access> {
        Ok(WebhookCallPolicy::manage(user))
    }

    async fn handle(call: &mut ReceivedCall, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        Ok(match process(call).await? {
            Processed::Queued => ActionResult::success(lang::get!("The call is queued again.")),
            Processed::Unknown => ActionResult::danger(lang::get!("No sender of that name is set up.")),
            Processed::Gone => ActionResult::danger(lang::get!("The call is gone.")),
            Processed::Refused => ActionResult::danger(lang::get!("It wasn't queued. The log has the error.")),
        })
    }
}

/// Queues the senders' jobs again for the selected calls.
#[derive(Action)]
pub struct ProcessSelectedAgain<U>(PhantomData<fn() -> U>);

impl<U: WebhooksUser> BulkAction for ProcessSelectedAgain<U> {
    type Model = ReceivedCall;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<ReceivedCall, ()>) -> ActionDefinition<ReceivedCall, ()> {
        definition
            .label("Process again")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("The job runs again for each call, even if it has already done its work.")
            .without_database_transactions()
    }

    async fn authorize(user: &U, _call: &ReceivedCall) -> laravel::Result<Access> {
        Ok(WebhookCallPolicy::manage(user))
    }

    async fn handle(call: &mut ReceivedCall, _user: &U, _input: &()) -> laravel::Result<()> {
        match process(call).await? {
            Processed::Queued => Ok(()),
            Processed::Unknown => Err(Skip(lang::get!("No sender of that name is set up.")).into()),
            Processed::Gone => Err(Skip(lang::get!("The call is gone.")).into()),
            Processed::Refused => Err(Fail(lang::get!("It wasn't queued. The log has the error.")).into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{at, json_column};

    #[test]
    fn a_place_of_the_json_is_named_with_dots() {
        assert_eq!(json_column("order.number"), "payload->order->number");
        let payload = json!({ "order": { "number": "A-7" } });
        assert_eq!(at(&payload, "order.number"), Some(&json!("A-7")));
        assert_eq!(at(&payload, "order.total"), None);
    }
}
