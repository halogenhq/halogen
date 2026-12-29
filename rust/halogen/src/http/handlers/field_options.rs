use laravel::prelude::*;

use crate::form::options::{FieldOptions, OptionsQuery, icon_options};
use crate::form::{Field, field_of_page, located, search_results, value_labels};
use crate::panel::AnyPanel;
use crate::resource::RecordOptions;
use crate::schema::Operation;
use crate::tenancy::Segments;
use crate::{Panel, Resource};
use crate::{PanelId, PanelUser};

// Only for a user who may `view_any` the related model's records, whose query scope the options keep to.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let resource = panel.resource_at(&user, &slug).await?;
    options(&panel, &user, &*resource, &field, &request).await
}

pub(crate) async fn options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    field: &str,
    request: &Request,
) -> laravel::Result<Json<FieldOptions>> {
    let query = OptionsQuery::of(request);
    let offered = async |related: &dyn Resource<U>, options: &RecordOptions| {
        let mut options = options.clone();
        options.set_search(query.search.as_deref());
        options.set_except(query.record.as_deref());
        if let Some(page) = query.page {
            options.set_page(page);
        }
        let found = related.reads().record_options(user, &options).await?;
        Ok::<_, laravel::Error>(Json(match query.page {
            Some(_) => FieldOptions::Page(found),
            None => FieldOptions::List(found.into_items()),
        }))
    };
    let access = resource.schema().field_access(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    let fields = resource.schema().form_fields();
    let operation = query.operation();
    let offers = |candidate: &&Field| candidate.loads_options() || candidate.related_value().is_some();
    let asked = field_of_page(fields.iter().copied().filter(offers), field, operation);
    let is_written = |asked: &Field| {
        [Operation::Create, Operation::Edit]
            .iter()
            .any(|on| asked.is_writable_on(*on))
    };
    let is_read_only = access.is_read_only(field) || asked.is_some_and(|asked| !is_written(asked));
    if let Some(morph) = asked.and_then(Field::morph) {
        if is_read_only {
            return Err(laravel::abort(403));
        }
        let Some(options) = morph.of(Some(&query.parent)) else {
            return Ok(Json(FieldOptions::List(Vec::new())));
        };
        let related = options.model().and_then(|model| panel.resource_of(model));
        let Some(related) = related else {
            return Err(laravel::abort(403));
        };
        panel.authorize_offered(user, &**related).await?;
        return offered(&**related, options).await;
    }
    let item = if field.contains('.') {
        let (item, locked) = located(fields.iter().copied(), &access, field, operation, &Field::loads_options)
            .ok_or_else(|| laravel::abort(404))?;
        if locked {
            return Err(laravel::abort(403));
        }
        // A polymorphic relation offers the records of the type that the item holds, which the search sends as `parent`.
        let options = item.record_options_of(&query.parent);
        if item.morph().is_some() && options.is_none() {
            return Ok(Json(FieldOptions::List(Vec::new())));
        }
        if let Some(options) = options {
            let related = options.model().and_then(|model| panel.resource_of(model));
            let Some(related) = related else {
                return Err(laravel::abort(403));
            };
            panel.authorize_offered(user, &**related).await?;
            return offered(&**related, options).await;
        }
        Some(item)
    } else {
        None
    };
    if let Some(options) = asked.and_then(Field::relationship) {
        // A read-only select shows its choice from the page's option labels and never searches.
        if is_read_only {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(Some(user), resource, field).await? else {
            return Err(laravel::abort(403));
        };
        panel.authorize_offered(user, related).await?;
        return offered(related, options).await;
    }
    if !resource.authorization().can_view_any(Some(user)).await? && !resource.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    let searched = item.or(asked);
    let icons = searched.and_then(Field::icons);
    let found = match searched {
        Some(searched) if !query.values.is_empty() => value_labels(searched, query.values.clone()).await?,
        Some(searched) => search_results(searched, query.search.as_deref().unwrap_or_default()).await?,
        None => None,
    };
    if let Some(only) = icons {
        if is_read_only {
            return Err(laravel::abort(403));
        }
        return Ok(Json(FieldOptions::Icons(icon_options(panel, only, &query))));
    }
    if let Some(found) = found {
        if is_read_only {
            return Err(laravel::abort(403));
        }
        return Ok(Json(FieldOptions::List(found)));
    }
    // A related value's options are the record's, so a read-only list shows them too.
    if let Some(options) = resource
        .reads()
        .related_options(user, field, query.record.as_deref())
        .await?
    {
        return Ok(Json(FieldOptions::Record(options)));
    }
    match searched.and_then(Field::options_from) {
        Some(options) => Ok(Json(FieldOptions::List(options.options(query.parent).await?))),
        None => Err(laravel::abort(404)),
    }
}
