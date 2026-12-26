use laravel::prelude::*;

use crate::form::options::OptionsQuery;
use crate::http::handlers::field_options::{morph_type, relationship};
use crate::panel::AnyPanel;
use crate::relation_manager::bind_for;
use crate::resource::Narrowing;
use crate::resource::select_table::select_table;
use crate::schema::{BuiltinActionName, SelectTable};
use crate::tenancy::{FiveSegments, Segments};
use crate::{Panel, PanelId, PanelUser, Resource};

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<SelectTable>> {
    let resource = panel.resource_at(&user, &slug).await?;
    of_field(&panel, &user, &*resource, &field, &request).await
}

// The user must see the select, be allowed to change it, and `view_any` the related records, or it is a `403`.
async fn of_field<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    field: &str,
    request: &Request,
) -> laravel::Result<Json<SelectTable>> {
    let access = resource.schema().form_access(user).await?;
    let query = OptionsQuery::of(request);
    let kind = query.parent.as_str().unwrap_or_default();
    let (related, mut options) = match morph_type(resource, field, kind, query.operation()) {
        Some(options) => {
            if !access.type_modals(field, kind).table_select {
                return Err(laravel::abort(403));
            }
            let related = options
                .model()
                .and_then(|model| panel.resource_of(model))
                .ok_or_else(|| laravel::abort(403))?;
            (&**related, options)
        }
        None => {
            if !access.select_modals(field).table_select {
                return Err(laravel::abort(403));
            }
            let related = panel
                .related(Some(user), resource, field)
                .await?
                .ok_or_else(|| laravel::abort(403))?;
            let options = relationship(resource, field, query.operation())
                .cloned()
                .ok_or_else(|| laravel::abort(404))?;
            (related, options)
        }
    };
    options.set_except(query.record.as_deref());
    let query = request.uri().query().unwrap_or_default();
    Ok(Json(
        select_table(panel, user, related, Narrowing::of_choices(options), query).await?,
    ))
}

pub(crate) mod relation_managers {
    use super::*;

    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, field))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<SelectTable>> {
        let manager = bind_for(
            &panel,
            &user,
            &slug,
            (&key, &relation),
            BuiltinActionName::Edit.as_str(),
        )
        .await?;
        of_field(&panel, &user, &*manager, &field, &request).await
    }
}

pub(crate) mod relation_manager_actions {
    use super::*;
    use crate::resource::engine::managers::LINKED;

    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action, field))): Params<Segments<FiveSegments>>,
        request: Request,
    ) -> laravel::Result<Json<SelectTable>> {
        if field != LINKED {
            return Err(laravel::abort(404));
        }
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let narrowing = manager.linkable_table(&user, &action).await?;
        let related = panel
            .resource_of(manager.identity().model())
            .ok_or_else(|| laravel::abort(404))?;
        let query = request.uri().query().unwrap_or_default();
        Ok(Json(select_table(&panel, &user, &**related, narrowing, query).await?))
    }
}
