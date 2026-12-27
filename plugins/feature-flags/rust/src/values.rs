use std::collections::HashMap;
use std::marker::PhantomData;

use halogen::action::Actions;
use halogen::store::{Capability, RecordStore};
use halogen::table::{
    FilterValue, SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
};
use halogen::widgets::{Context, TableWidget, Widget};
use halogen::{HasColor, HasLabel, HasOptions, Icon, RecordLink};
use laravel::db::{Builder, FromRow, col};
use laravel::feature::{self, Global, HasFeatures};
use laravel::lang;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::{ForgetValue, TurnValueOff, TurnValueOn};
use crate::flags::flag_of;
use crate::state::State;
use crate::store::{Counts, counts, kept};
use crate::{FeatureFlags, FeatureFlagsPolicy, FeatureFlagsUser};

// How Laravel stores whoever isn't signed in.
const GUESTS: &str = "__laravel_null";

/// What Laravel stored of a flag for one scope.
#[derive(halogen::Row, Serialize, Clone)]
pub struct StoredValue {
    #[row(key)]
    pub id: String,
    pub flag: String,
    /// As Laravel stores it, such as `User|42`.
    pub scope: String,
    /// The title of the record, or the scope where the user may not view the record or none is left.
    pub holder: String,
    pub holder_url: Option<String>,
    pub state: State,
    /// The JSON of a value that isn't on or off.
    pub value: Option<String>,
    pub is_changeable: bool,
    pub updated_at: Option<Timestamp>,
}

impl StoredValue {
    pub(crate) fn is_for_application(&self) -> bool {
        self.scope == Global.feature_key().as_str()
    }
}

#[derive(FromRow)]
struct Record {
    id: i64,
    name: String,
    scope: String,
    value: String,
    updated_at: Option<Timestamp>,
}

/// The values in Laravel's table, of the flags that the application still defines.
pub struct StoredValues;

impl<U: FeatureFlagsUser> TableSource<U> for StoredValues {
    type Row = StoredValue;

    const SORTABLE: &'static [&'static str] = &["id", "updated_at"];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["flag", "state"];

    async fn records(&self, query: &SourceQuery, user: &U) -> laravel::Result<SourcePage<StoredValue>> {
        let Some(table) = kept().await?.table else {
            return Ok(SourcePage {
                rows: Vec::new(),
                total: Some(0),
            });
        };
        let filter = |name: &str| query.filters.get(name).and_then(FilterValue::as_str);
        let flag = filter("flag");
        let names: Vec<String> = defined()
            .into_iter()
            .filter(|name| flag.is_none_or(|flag| name == flag))
            .collect();
        let state = match filter("state") {
            Some("on") => Some(State::On),
            Some("off") => Some(State::Off),
            Some("other") => Some(State::Other),
            _ => None,
        };
        let counted = counts(&table, names.clone()).await?;
        let mut records = table.filter(col("name").is_in(names));
        records = match state {
            Some(State::On) => records.filter(col("value").eq("true")),
            Some(State::Off) => records.filter(col("value").eq("false")),
            Some(_) => records.filter(col("value").is_not_in(["true", "false"])),
            None => records,
        };
        let total = match &query.search {
            Some(search) => {
                let scopes = scopes_matching(search, user).await?;
                records = records.filter(col("scope").contains(search) | col("scope").is_in(scopes));
                records.count().await?
            }
            None => counted.values().map(|counts| counts.of(state)).sum(),
        };
        for (column, direction) in &query.sort {
            records = records.order_by(match direction {
                SortDirection::Asc => col(*column).asc(),
                SortDirection::Desc => col(*column).desc(),
            });
        }
        let records: Vec<Record> = records.offset(query.offset()).limit(query.per_page).get().await?;
        let rows = read(records, user, |name| counted.get(name).copied().unwrap_or_default()).await?;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl<U: FeatureFlagsUser> RecordStore<U> for StoredValues {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Exists];

    async fn find(&self, key: &str, user: &U) -> laravel::Result<Option<StoredValue>> {
        let Some((table, record)) = record(key).await? else {
            return Ok(None);
        };
        let counted = counts(&table, vec![record.name.clone()]).await?;
        let counted = counted.values().copied().next().unwrap_or_default();
        Ok(read(vec![record], user, |_| counted).await?.pop())
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(record(key).await?.is_some())
    }
}

fn defined() -> Vec<String> {
    feature::defined().map(|flag| flag.name().to_owned()).collect()
}

async fn record(key: &str) -> laravel::Result<Option<(Builder, Record)>> {
    let (Ok(id), Some(table)) = (key.parse::<i64>(), kept().await?.table) else {
        return Ok(None);
    };
    let found: Option<Record> = table
        .clone()
        .filter(col("id").eq(id) & col("name").is_in(defined()))
        .first()
        .await?;
    Ok(found.map(|record| (table, record)))
}

// What Laravel stores for the records that the user finds by a scope's column.
async fn scopes_matching<U: FeatureFlagsUser>(search: &str, user: &U) -> laravel::Result<Vec<String>> {
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let panel = halogen::panel::<U>().await?;
    let mut scopes = Vec::new();
    for scope in &plugin.scopes {
        let found = scope.search(&panel, user, search).await?;
        scopes.extend(found.into_iter().map(|holder| holder.stored));
    }
    Ok(scopes)
}

async fn read<U: FeatureFlagsUser>(
    records: Vec<Record>,
    user: &U,
    counts_of: impl Fn(&str) -> Counts,
) -> laravel::Result<Vec<StoredValue>> {
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let scopes: Vec<String> = records.iter().map(|record| record.scope.clone()).collect();
    let links: HashMap<String, (usize, RecordLink)> = plugin
        .named(user, &scopes)
        .await?
        .into_iter()
        .map(|(stored, (at, holder))| (stored, (at, holder.link)))
        .collect();
    let application = Global.feature_key();
    let values = records.into_iter().filter_map(|record| {
        let flag = feature::find(&record.name)?;
        let (holder, holder_url, takes) = match links.get(&record.scope) {
            Some((at, link)) => (
                link.title.clone(),
                link.url.clone(),
                plugin.scope_of(&flag) == Some(*at),
            ),
            None if record.scope == application.as_str() => {
                (lang::get!("The whole application"), None, flag.is_for::<Global>())
            }
            None if record.scope == GUESTS => (lang::get!("Guests"), None, false),
            None => (record.scope.clone(), None, false),
        };
        let state = State::of(&record.value);
        Some(StoredValue {
            id: record.id.to_string(),
            holder,
            holder_url,
            state,
            value: (state == State::Other).then_some(record.value),
            is_changeable: takes && !flag.is_rich() && counts_of(&record.name).other == 0,
            flag: record.name,
            scope: record.scope,
            updated_at: record.updated_at,
        })
    });
    Ok(values.collect())
}

// The table of a flag's page, which has no place in the sidebar.
#[halogen::resource(
    store = StoredValues,
    policy = FeatureFlagsPolicy,
    slug = "feature-flag-values",
    model_label = "stored value",
    plural_model_label = "stored values",
    record_title_attribute = StoredValue::holder,
    navigation = false,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: FeatureFlagsUser> halogen::StoreHooks for StoredValueResource<U> {
    fn table(table: Table<StoredValue>) -> Table<StoredValue> {
        table
            .columns((
                TextColumn::new(StoredValue::holder)
                    .label("For")
                    .searchable()
                    .url_with(|value: &StoredValue| value.holder_url.clone()),
                TextColumn::new(StoredValue::flag).label("Flag"),
                TextColumn::new(StoredValue::state)
                    .label("State")
                    .badge()
                    .labels(State::options())
                    .colors(State::colors())
                    .description_with(|value: &StoredValue| value.value.clone()),
                TextColumn::new(StoredValue::updated_at)
                    .label("Changed")
                    .since()
                    .sortable(),
            ))
            .default_sort(StoredValue::updated_at, SortDirection::Desc)
            .filters((
                SelectFilter::new(StoredValue::flag)
                    .label("Flag")
                    .options_with(|_user: U| async { Ok(defined().into_iter().map(|name| (name.clone(), name))) }),
                SelectFilter::new(StoredValue::state)
                    .label("State")
                    .options([State::On, State::Off, State::Other].map(|state| (state, state.label()))),
            ))
            .empty_state_heading("No stored values")
            .empty_state_description("The flag's rule decides at the first check, and its answer shows here.")
            .empty_state_icon(Icon::Flag)
            .paginated([10, 25, 50])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<TurnValueOn<U>>()
            .add::<TurnValueOff<U>>()
            .add::<ForgetValue<U>>()
    }
}

/// The stored values of the page's flag. A store has no query that could keep the table to them, so it opens on a
/// filter.
#[derive(Widget)]
pub struct ValuesOfFlag<U>(PhantomData<fn() -> U>);

impl<U: FeatureFlagsUser> Widget for ValuesOfFlag<U> {
    type User = U;
    type Filters = ();
    type Content = TableWidget<StoredValueResource<U>>;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(lang::get!("Stored values"))
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<TableWidget<StoredValueResource<U>>> {
        let values = TableWidget::new().record_actions();
        Ok(match context.record_key().and_then(flag_of) {
            Some(flag) => values.filter("flag", flag.name()),
            None => values,
        })
    }
}
