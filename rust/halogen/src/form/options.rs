use std::borrow::Cow;
use std::collections::BTreeMap;

use laravel::http::Request;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::form::fields::repeater::item_key;
use crate::form::{
    Field, FieldAccess, FormSpec, Items, SelectModals, adds_choices, item_form_fields, item_search_result_labels,
    located, search_result_labels, search_results, shown_item_fields, with_new_items,
};
use crate::icon_nodes;
use crate::model_type::ModelType;
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, RecordOptions, asked_text};
use crate::schema::props::{OptionLabel, OptionLabels};
use crate::schema::{CheckboxListOptions, Icon, IconNodes, IconOptions, Operation, SelectOption};
use crate::{PanelUser, Resource};

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum FieldOptions {
    List(Vec<SelectOption>),
    Page(Paginator<SelectOption>),
    Record(CheckboxListOptions),
    Icons(IconOptions),
}

/// What the query string of a field's options asks for.
#[derive(Debug, Default)]
pub(crate) struct OptionsQuery {
    pub(crate) search: Option<String>,
    pub(crate) page: Option<u64>,
    // The route key of the record that the form edits, whose page's field answers.
    pub(crate) record: Option<String>,
    // One parent's value, or a list of several parents', in order.
    pub(crate) parent: Value,
    // The values that a field holds outside the page that it searched, whose labels it asks for.
    pub(crate) values: Vec<String>,
}

// The most values whose labels one request asks for.
const VALUES_LIMIT: usize = 50;

impl OptionsQuery {
    pub(crate) fn of(request: &Request) -> Self {
        let (mut query, mut parents) = (Self::default(), Vec::new());
        for (key, value) in form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes()) {
            let value = asked_text(&value);
            let value = value.as_str();
            match &*key {
                "parent[]" => parents.push(Value::from(value)),
                "values[]" if !value.is_empty() && query.values.len() < VALUES_LIMIT => {
                    query.values.push(value.to_owned())
                }
                _ if value.is_empty() => {}
                "search" => query.search = Some(value.to_owned()),
                // A page that isn't a number is the first.
                "page" => query.page = Some(value.parse().unwrap_or(1)),
                "record" => query.record = Some(value.to_owned()),
                "parent" => query.parent = Value::from(value),
                _ => {}
            }
        }
        if !parents.is_empty() {
            query.parent = Value::Array(parents);
        }
        query
    }

    pub(crate) fn operation(&self) -> Operation {
        operation_of(self.record.as_deref())
    }
}

/// The page whose field a request asks about: the edit page when it names the `record` that the form edits.
pub(crate) fn operation_of(record: Option<&str>) -> Operation {
    match record.map(str::trim) {
        None | Some("") => Operation::Create,
        Some(_) => Operation::Edit,
    }
}

pub(crate) async fn form_options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    form: &FormSpec,
    (access, operation): (&FieldAccess, Operation),
    field: &str,
    query: OptionsQuery,
) -> laravel::Result<FieldOptions> {
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let (found, locked) =
        located(form.fields(), access, field, operation, &Field::loads_options).ok_or_else(|| laravel::abort(404))?;
    // A read-only select shows its choice from the page's option labels and never searches.
    if locked {
        return Err(laravel::abort(403));
    }
    if let Some(only) = found.icons() {
        return Ok(FieldOptions::Icons(icon_options(panel, only, &query)));
    }
    if let Some(morph) = found.morph()
        && morph.of(Some(&query.parent)).is_none()
    {
        return Ok(FieldOptions::List(Vec::new()));
    }
    if let Some(options) = found.record_options_of(&query.parent) {
        let related = options
            .model()
            .and_then(|model| panel.resource_of(model))
            .ok_or_else(|| laravel::abort(404))?;
        panel.authorize_offered(user, &**related).await?;
        let mut options = options.clone();
        options.set_search(query.search.as_deref());
        if let Some(page) = query.page {
            options.set_page(page);
        }
        let found = related.reads().record_options(user, &options).await?;
        return Ok(match query.page {
            Some(_) => FieldOptions::Page(found),
            None => FieldOptions::List(found.into_items()),
        });
    }
    if let Some(found) = search_results(found, query.search.as_deref().unwrap_or_default()).await? {
        return Ok(FieldOptions::List(found));
    }
    match found.options_from() {
        Some(options) => Ok(FieldOptions::List(options.options(query.parent).await?)),
        None => Err(laravel::abort(404)),
    }
}

pub(crate) fn icon_options<U: PanelUser>(panel: &AnyPanel<U>, only: &[Icon], query: &OptionsQuery) -> IconOptions {
    let offered = if only.is_empty() {
        icon_nodes::offered(panel.branding.icon_sets.iter().map(|set| set.id))
    } else {
        only.to_vec()
    };
    icon_nodes::options(
        offered,
        query.search.as_deref().unwrap_or_default(),
        query.page.unwrap_or(1),
    )
}

/// The drawings of the icons that the form's icon pickers hold in `values`, by field, and for one in a list's items,
/// by its path.
pub(crate) fn icon_labels<'a>(
    fields: impl IntoIterator<Item = &'a Field> + Clone,
    values: &'a Map<String, Value>,
    operation: Operation,
) -> BTreeMap<String, IconNodes> {
    let own = fields
        .clone()
        .into_iter()
        .map(|field| (field.name().to_owned(), field, values.get(field.name())));
    let items = shown_item_fields(fields, values, operation)
        .into_iter()
        .map(|item| (item.path, item.field, item.values.get(item.field.name())));
    let mut labels: BTreeMap<String, IconNodes> = BTreeMap::new();
    for (path, field, value) in own.chain(items) {
        let Some(icon) = value.and_then(Value::as_str).filter(|_| field.icons().is_some()) else {
            continue;
        };
        let nodes = icon_nodes::of_names([icon]);
        if !nodes.is_empty() {
            labels.entry(path).or_default().extend(nodes);
        }
    }
    labels
}

/// Grants `user` the modals of the relationship selects of `form`, and of its items', that they may change, as the
/// panel's resource of each related model allows: creating a record under its `create`, editing the chosen one, which its
/// `update` decides per record, and choosing from its table. A user whom the related resource doesn't allow to
/// `view_any` gets none, as the select offers them no record.
pub(crate) async fn grant_select_modals<U: Send + Sync + 'static>(
    form: &FormSpec,
    user: &U,
    access: &mut FieldAccess,
) -> laravel::Result<()> {
    if !selects(form.fields()).any(|(_, options)| options.opens_modals()) {
        return Ok(());
    }
    grant_modals(&*crate::panel::current::<U>().await?, form, user, access).await
}

/// The records that each select of `fields`, and of their items, offers, with the select's path.
pub(crate) fn selects<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
) -> impl Iterator<Item = (String, &'a RecordOptions)> {
    fields
        .into_iter()
        .flat_map(|field| std::iter::once((field.name().to_owned(), field)).chain(item_form_fields([field])))
        .flat_map(|(path, field)| field.record_options().map(move |options| (path.clone(), options)))
}

fn grant_modals<'a, U: Send + Sync + 'static>(
    panel: &'a AnyPanel<U>,
    form: &'a FormSpec,
    user: &'a U,
    access: &'a mut FieldAccess,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        for field in form.fields() {
            if access.is_locked(field.name()) {
                continue;
            }
            if let Some(options) = field.relationship() {
                let modals = modals_of(panel, user, options).await?;
                access.grant_select_modals(field.name(), modals);
            }
            for (kind, options) in field.morph().into_iter().flat_map(|morph| &morph.types) {
                let modals = modals_of(panel, user, options).await?;
                access.grant_type_modals(field.name(), kind, modals);
            }
            for kind in field.items().into_iter().flat_map(Items::kinds) {
                let key = item_key(field.name(), kind.block);
                let mut items = access.items.remove(&key).unwrap_or_default();
                grant_modals(panel, kind.form, user, &mut items).await?;
                if items != FieldAccess::default() {
                    access.items.insert(key, items);
                }
            }
        }
        Ok(())
    })
}

async fn modals_of<U: Send + Sync + 'static>(
    panel: &AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
) -> laravel::Result<SelectModals> {
    if !options.opens_modals() {
        return Ok(SelectModals::default());
    }
    let Some(related) = viewable(Some(panel), user, options).await? else {
        return Ok(SelectModals::default());
    };
    if panel.refused_offer(related).await?.is_some() {
        return Ok(SelectModals::default());
    }
    let is_nested = related.identity().parent_model().is_some();
    Ok(SelectModals {
        create_option_form: options.has_create_option_form()
            && !is_nested
            && related.authorization().can_create(user).await?,
        edit_option_form: options.has_edit_option_form() && !is_nested,
        table_select: options.has_table_select(),
    })
}

/// Why a form of filters, which no record keeps, can't serve what `field` chooses from.
pub(crate) fn unserved_choice(field: &Field) -> Option<&'static str> {
    if field.is_unique() {
        Some("a `unique` rule needs a table: remove it")
    } else if field.relationship().is_some_and(|options| options.model().is_none()) {
        Some("its related model is unknown, so no resource can serve its options: list them with `options`")
    } else if selects([field]).any(|(_, options)| options.opens_modals()) {
        Some(
            "filters serve no option form and no table to choose from: drop `create_option_form`, `edit_option_form` \
             and `table_select`",
        )
    } else {
        None
    }
}

/// Whether what `form` holds has labels or drawings that its page preloads.
pub(crate) fn has_option_labels(form: &FormSpec) -> bool {
    let items = item_form_fields(form.fields());
    form.fields()
        .chain(items.into_iter().map(|(_, field)| field))
        .any(Field::has_option_labels)
}

// Without a panel, a relationship select's choices have no labels.
pub(crate) async fn form_option_labels<U: Send + Sync + 'static>(
    panel: Option<&AnyPanel<U>>,
    user: &U,
    form: &FormSpec,
    values: &Map<String, Value>,
    operation: Operation,
) -> laravel::Result<OptionLabels> {
    let mut labels = OptionLabels::default();
    let shown: Vec<&Field> = form.fields().filter(|field| !field.is_hidden_on(operation)).collect();
    let values = &if operation != Operation::View && adds_choices(shown.iter().copied()) {
        let access = form.access(user).await?;
        Cow::Owned(with_new_items(
            shown.iter().copied(),
            operation,
            &access,
            values.clone(),
        ))
    } else {
        Cow::Borrowed(values)
    };
    for field in &shown {
        let (Some(options), Some(value)) = (
            field.record_options_in(values),
            values.get(field.name()).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let Some(related) = viewable(panel, user, options).await? else {
            continue;
        };
        // A `#[belongs_to_many]` field's value is a list of keys, which gets a list of options.
        let keys = match value {
            Value::Array(keys) => keys.as_slice(),
            key => std::slice::from_ref(key),
        };
        let mut chosen = related
            .reads()
            .record_options_for(Some(user), options, keys)
            .await?
            .into_iter()
            .flatten();
        let label = match value {
            Value::Array(_) => OptionLabel::Options(chosen.collect()),
            _ => match chosen.next() {
                Some(option) => OptionLabel::Label(option.label),
                None => continue,
            },
        };
        labels.0.insert(field.name().to_owned(), label);
    }
    for field in &shown {
        if let Some(value) = values.get(field.name())
            && let Some(label) = search_result_labels(field, value).await?
        {
            labels.0.insert(field.name().to_owned(), serde_json::from_value(label)?);
        }
    }
    for (path, label) in item_search_result_labels(shown.iter().copied(), values, operation).await? {
        labels.0.insert(path, serde_json::from_value(label)?);
    }
    for (path, options) in item_option_labels(panel, Some(user), shown.iter().copied(), values, operation).await? {
        labels.0.insert(path, OptionLabel::Options(options));
    }
    let icons = icon_labels(shown, values, operation);
    labels
        .0
        .extend(icons.into_iter().map(|(path, nodes)| (path, OptionLabel::Icons(nodes))));
    Ok(labels)
}

// Two types of a polymorphic relation may share a key, so each of its records names its type as `parent`.
pub(crate) async fn item_option_labels<'a, U: Send + Sync + 'static>(
    panel: Option<&AnyPanel<U>>,
    user: Option<&U>,
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    operation: Operation,
) -> laravel::Result<BTreeMap<String, Vec<SelectOption>>> {
    // The keys chosen at each path, and at a polymorphic relation's, of each type.
    type Chosen<'o> = BTreeMap<(String, Option<String>), (&'o RecordOptions, Vec<Value>)>;
    let mut chosen = Chosen::new();
    for item in shown_item_fields(fields, values, operation) {
        let name = item.field.name();
        let (Some(options), Some(value)) = (
            item.field.record_options_in(item.values),
            item.values.get(name).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let kind = item
            .field
            .morph()
            .and_then(|morph| item.values.get(morph.kind))
            .and_then(crate::table::option_text);
        let (_, keys) = chosen.entry((item.path, kind)).or_insert_with(|| (options, Vec::new()));
        if !keys.contains(value) {
            keys.push(value.clone());
        }
    }
    let mut labels: BTreeMap<String, Vec<SelectOption>> = BTreeMap::new();
    for ((path, kind), (options, keys)) in chosen {
        let Some(related) = panel
            .zip(options.model())
            .and_then(|(panel, model)| panel.resource_of(model))
        else {
            continue;
        };
        if !related.authorization().can_view_any(user).await? {
            continue;
        }
        let found = related.reads().record_options_for(user, options, &keys).await?;
        let found = found.into_iter().flatten().map(|mut option| {
            if kind.is_some() {
                option.parent.clone_from(&kind);
            }
            option
        });
        labels.entry(path).or_default().extend(found);
    }
    Ok(labels)
}

async fn viewable<'p, U: Send + Sync + 'static>(
    panel: Option<&'p AnyPanel<U>>,
    user: &U,
    options: &RecordOptions,
) -> laravel::Result<Option<&'p dyn Resource<U>>> {
    let Some(related) = panel
        .zip(options.model())
        .and_then(|(panel, model)| panel.resource_of(model))
    else {
        return Ok(None);
    };
    Ok(related
        .authorization()
        .can_view_any(Some(user))
        .await?
        .then_some(&**related))
}

pub(crate) fn related_models(form: &FormSpec) -> Vec<(&'static str, ModelType)> {
    let items = item_form_fields(form.fields());
    form.fields()
        .chain(items.into_iter().map(|(_, field)| field))
        .flat_map(|field| field.related_models())
        .collect()
}

pub(crate) fn related_resources<'p, U>(
    panel: &'p AnyPanel<U>,
    form: &FormSpec,
) -> Vec<(&'static str, &'p dyn Resource<U>)> {
    related_models(form)
        .into_iter()
        .filter_map(|(field, model)| Some((field, &**panel.resource_of(model)?)))
        .collect()
}
