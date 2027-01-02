// The forms that a select creates and edits its options in. They save through the related model's resource, under its
// policy, with its validation, hooks and events, whichever form holds the select.

use laravel::http::HeaderMap;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Str;
use serde_json::{Map, Value};

use super::resources::respond_with;
use crate::form::options::{OptionsQuery, form_option_labels, operation_of};
use crate::form::{Field, FieldAccess, download_urls, file_details, file_urls, located};
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{
    PageForm, RecordOptions, SavedRecord, Update, Write, WriteKind, default_labels, option_labels, starting_values,
};
use crate::schema::{Operation, OptionForm, SelectOption};
use crate::tenancy::Segments;
use crate::version::ExpectedVersion;
use crate::{Panel, PanelId, PanelUser, Resource};

/// What the URLs of a select's modals send: the type of a polymorphic relation's record select, and the record that the
/// form edits.
#[laravel::query]
pub(crate) struct OfType {
    pub(super) parent: Option<String>,
    pub(super) record: Option<String>,
}

impl OfType {
    pub(super) fn asked_by(request: &Request) -> Self {
        let query = OptionsQuery::of(request);
        Self {
            parent: query.parent.as_str().map(str::to_owned),
            record: query.record,
        }
    }
}

/// The form that holds the select, which the route's parameters before the field's name find.
pub(crate) trait Host: 'static {
    /// The records that the select at `field` offers. A user who may not open the form or write the field gets an
    /// error.
    fn options<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        keys: &[String],
        field: &str,
        of: &OfType,
    ) -> impl Future<Output = laravel::Result<RecordOptions>> + Send;
}

pub(crate) mod hosts {
    use super::*;
    use crate::form::FormSpec;
    use crate::relation_manager::bind_for;
    use crate::resource::RunsOn;
    use crate::resource::pages::refuse_read_only;
    use crate::schema::BuiltinActionName;

    pub(crate) struct ResourceForm;
    pub(crate) struct RecordAction;
    pub(crate) struct ResourceAction;
    pub(crate) struct BulkAction;
    pub(crate) struct ManagerForm;
    pub(crate) struct ManagerRecordAction;
    pub(crate) struct ManagerBulkAction;

    // A modal's form has no record of its own, so its fields are those of a create.
    async fn of_modal<U: PanelUser>(
        user: &U,
        form: &FormSpec,
        field: &str,
        of: &OfType,
    ) -> laravel::Result<RecordOptions> {
        chosen_from(form.fields(), &form.access(user).await?, Operation::Create, field, of)
    }

    async fn of_action<U: PanelUser>(
        resource: &dyn Resource<U>,
        user: &U,
        (on, action): (RunsOn<'_>, &str),
        field: &str,
        of: &OfType,
    ) -> laravel::Result<RecordOptions> {
        refuse_read_only(resource, user, action, on).await?;
        let form = resource.actions().action_form(user, on, action).await?;
        of_modal(user, form, field, of).await
    }

    impl Host for ResourceForm {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug] = keys else {
                return Err(laravel::abort(404));
            };
            let resource = panel.resource_at(user, slug).await?;
            of_schema(&*resource, user, field, of).await
        }
    }

    impl Host for RecordAction {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, key, action] = keys else {
                return Err(laravel::abort(404));
            };
            let resource = panel.resource_at(user, slug).await?;
            of_action(&*resource, user, (RunsOn::Record(key), action), field, of).await
        }
    }

    impl Host for ResourceAction {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, action] = keys else {
                return Err(laravel::abort(404));
            };
            let resource = panel.resource_at(user, slug).await?;
            of_action(&*resource, user, (RunsOn::NoRecord, action), field, of).await
        }
    }

    impl Host for BulkAction {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, action] = keys else {
                return Err(laravel::abort(404));
            };
            let resource = panel.list_at(user, slug).await?;
            of_action(&*resource, user, (RunsOn::Selection, action), field, of).await
        }
    }

    impl Host for ManagerForm {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, key, relation] = keys else {
                return Err(laravel::abort(404));
            };
            let edit = BuiltinActionName::Edit.as_str();
            let manager = bind_for(panel, user, slug, (key, relation), edit).await?;
            of_schema(&*manager, user, field, of).await
        }
    }

    impl Host for ManagerRecordAction {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, key, relation, related, action] = keys else {
                return Err(laravel::abort(404));
            };
            let manager = bind_for(panel, user, slug, (key, relation), action).await?;
            let form = manager
                .actions()
                .action_form(user, RunsOn::Record(related), action)
                .await?;
            of_modal(user, form, field, of).await
        }
    }

    impl Host for ManagerBulkAction {
        async fn options<U: PanelUser>(
            panel: &AnyPanel<U>,
            user: &U,
            keys: &[String],
            field: &str,
            of: &OfType,
        ) -> laravel::Result<RecordOptions> {
            let [slug, key, relation, action] = keys else {
                return Err(laravel::abort(404));
            };
            let manager = bind_for(panel, user, slug, (key, relation), action).await?;
            let form = manager.actions().action_form(user, RunsOn::Selection, action).await?;
            of_modal(user, form, field, of).await
        }
    }
}

pub(super) async fn of_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    field: &str,
    of: &OfType,
) -> laravel::Result<RecordOptions> {
    let access = resource.schema().field_access(user).await?;
    let operation = operation_of(of.record.as_deref());
    chosen_from(resource.schema().form_fields(), &access, operation, field, of)
}

// A type that the relation doesn't offer, an unknown field and one that the user may not write are a `403`.
fn chosen_from<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    access: &'a FieldAccess,
    operation: Operation,
    field: &str,
    of: &OfType,
) -> laravel::Result<RecordOptions> {
    let offers = |field: &Field| field.record_options().next().is_some();
    let kind = Value::from(of.parent.as_deref().unwrap_or_default());
    located(fields, access, field, operation, &offers)
        .filter(|(_, locked)| !locked)
        .and_then(|(select, _)| select.record_options_of(&kind))
        .cloned()
        .ok_or_else(|| laravel::abort(403))
}

// The resource of the select's records, when it declares the modal and offers the user them.
pub(super) async fn related_to<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
    is_declared: bool,
) -> laravel::Result<&'p dyn Resource<U>> {
    let related = options
        .model()
        .filter(|_| is_declared)
        .and_then(|model| panel.resource_of(model))
        .ok_or_else(|| laravel::abort(403))?;
    panel.authorize_offered(user, &**related).await?;
    Ok(&**related)
}

// As `related_to`, for a form that writes a record: a nested resource's are written under the parent in the URL alone.
async fn written_to<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
    is_declared: bool,
) -> laravel::Result<&'p dyn Resource<U>> {
    let related = related_to(panel, user, options, is_declared).await?;
    if related.identity().parent_model().is_some() {
        return Err(laravel::abort(403));
    }
    Ok(related)
}

async fn creates<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
) -> laravel::Result<&'p dyn Resource<U>> {
    let related = written_to(panel, user, options, options.has_create_option_form()).await?;
    if !related.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    Ok(related)
}

async fn edits<'p, U: PanelUser>(
    panel: &'p AnyPanel<U>,
    user: &U,
    options: &RecordOptions,
    key: &str,
) -> laravel::Result<(&'p dyn Resource<U>, String)> {
    let related = written_to(panel, user, options, options.has_edit_option_form()).await?;
    let key = related.reads().route_key_of(user, key).await?;
    Ok((related, key.ok_or_else(|| laravel::abort(404))?))
}

fn last(keys: &mut Vec<String>) -> laravel::Result<String> {
    keys.pop().ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn create<U: PanelUser, I: PanelId, H: Host>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(mut keys)): Params<Segments<Vec<String>>>,
    Query(of): Query<OfType>,
) -> laravel::Result<Json<OptionForm>> {
    let field = last(&mut keys)?;
    let options = H::options(&panel, &user, &keys, &field, &of).await?;
    let related = creates(&panel, &user, &options).await?;
    let (form, option_labels) = match options.create_form() {
        Some(form) => {
            let (shown, access) = related.schema().create_option_form_for(&user, &form).await?;
            let start = starting_values(form.fields(), Operation::Create, &access);
            let labels = form_option_labels(Some(&panel), &user, &form, &start, Operation::Create).await?;
            (shown, labels)
        }
        None => {
            let access = related.schema().create_form_access(&user, Map::new()).await?;
            let labels = default_labels(&panel, &user, related, &access).await?;
            let labels = serde_json::from_value(Value::Object(labels))?;
            (related.schema().form_schema_for(&access), labels)
        }
    };
    let schema = related.schema().declared();
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.create.title", &[("label", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        icon_nodes: icon_nodes::of(&form),
        form,
        option_labels,
        ..OptionForm::default()
    }))
}

pub(crate) async fn store<U: PanelUser, I: PanelId, H: Host>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(mut keys)): Params<Segments<Vec<String>>>,
    Query(of): Query<OfType>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let option = async {
        let field = last(&mut keys)?;
        let options = H::options(&panel, &user, &keys, &field, &of).await?;
        let related = creates(&panel, &user, &options).await?;
        let writes = related.writes().ok_or_else(|| laravel::abort(404))?;
        let resources = panel.related_resources(related);
        let write = Write::unversioned(WriteKind::Form, input).asking(Precognition::current());
        let saved = match options.create_form() {
            Some(form) => writes.store_with_form(&user, &form, write, &resources).await?,
            None => writes.store(&user, write, &resources).await?,
        };
        saved_option(&user, &options, related, saved).await
    };
    chosen(&panel, option.await)
}

pub(crate) async fn edit<U: PanelUser, I: PanelId, H: Host>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(mut keys)): Params<Segments<Vec<String>>>,
    Query(of): Query<OfType>,
) -> laravel::Result<Json<OptionForm>> {
    let (key, field) = (last(&mut keys)?, last(&mut keys)?);
    let options = H::options(&panel, &user, &keys, &field, &of).await?;
    let (related, key) = edits(&panel, &user, &options, &key).await?;
    let mut seen = related.reads().edit_record(&user, &key).await?;
    let record = seen.take_values();
    let form = match seen.form() {
        Some(PageForm::OfRecord(form)) => form.clone(),
        Some(PageForm::Seen(access)) => related.schema().form_schema_for(access),
        None => return Err(laravel::abort(404)),
    };
    let schema = related.schema().declared();
    let labels = option_labels(&panel, Some(&user), related, &record, Operation::Edit).await?;
    let fields = related.schema().form_fields();
    let file_urls = file_urls(fields.iter().copied(), &record, seen.files()).await?;
    let download_urls = download_urls(fields.iter().copied(), &record, seen.files()).await?;
    let file_details = file_details(fields, &record, seen.files()).await?;
    Ok(Json(OptionForm {
        heading: panel
            .trans("resources.pages.edit.title", &[("title", &schema.model_label)])
            .upper_first(),
        resource_url: format!("{}/{}", panel.base_path(), schema.slug),
        resource: schema.slug,
        icon_nodes: icon_nodes::of(&form),
        form,
        record: Some(Some(record)),
        record_key: Some(key),
        option_labels: serde_json::from_value(Value::Object(labels))?,
        file_urls,
        download_urls,
        file_details,
    }))
}

pub(crate) async fn update<U: PanelUser, I: PanelId, H: Host>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(mut keys)): Params<Segments<Vec<String>>>,
    Query(of): Query<OfType>,
    headers: HeaderMap,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let option = async {
        let (key, field) = (last(&mut keys)?, last(&mut keys)?);
        let options = H::options(&panel, &user, &keys, &field, &of).await?;
        let (related, key) = edits(&panel, &user, &options, &key).await?;
        let version = ExpectedVersion::of_request(&headers, &key);
        let updated = related
            .writes()
            .ok_or_else(|| laravel::abort(404))?
            .update(
                &user,
                &key,
                Write::new(WriteKind::Form, input, version).asking(Precognition::current()),
                &panel.related_resources(related),
            )
            .await?;
        match updated {
            Update::Saved(saved) => saved_option(&user, &options, related, saved).await.map(Some),
            Update::Conflict(mut conflict) => {
                let access = related.schema().field_access(&user).await?;
                access.unseen().leave_out_of(&mut conflict.theirs);
                inertia::flash("conflict", conflict.flashed(&key))?;
                Ok(None)
            }
        }
    };
    let option = match option.await {
        Ok(Some(option)) => Ok(option),
        // A conflict goes back to the modal, as an edit page's does.
        Ok(None) => return Ok(Redirect::back().into_response()),
        Err(error) => Err(error),
    };
    chosen(&panel, option)
}

// A type of a polymorphic relation labels its records as its own search does.
async fn saved_option<U: PanelUser>(
    user: &U,
    options: &RecordOptions,
    related: &dyn Resource<U>,
    saved: SavedRecord,
) -> laravel::Result<SelectOption> {
    let keys = [saved.model_key];
    let found = related.reads().record_options_for(Some(user), options, &keys).await?;
    let [key] = keys;
    Ok(found.into_iter().next().flatten().unwrap_or_else(|| {
        let value = crate::table::option_text(&key).unwrap_or_default();
        let label = saved.title.unwrap_or_else(|| value.clone());
        SelectOption::new(value, label)
    }))
}

fn chosen<U: PanelUser>(panel: &AnyPanel<U>, option: laravel::Result<SelectOption>) -> laravel::Result<Response> {
    respond_with(
        panel,
        option,
        |_| None,
        |option| {
            // Flashing fails only without Inertia's middleware, which every panel route has.
            let _ = inertia::flash("option", option);
            Redirect::back()
        },
    )
}
