use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::form::update_state;
use crate::http::PanelUser;
use crate::resource::Resource;
use crate::schema::{FormStatePatch, Operation};
use crate::tenancy::Segments;

/// The save that a form's page makes, which a live update and a form action are authorized as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub(super) enum Save {
    Create,
    Update,
}

/// A live field's change in a form that a page saves: the save of the page the form is on, the
/// record's route key on the edit page, the field that changed, by its name or its path in a list's
/// items, and the form's state, by field, as the browser holds it.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub(crate) struct FormStateUpdate {
    pub(super) action: Save,
    #[serde(default)]
    pub(super) key: Option<String>,
    pub(super) field: String,
    #[serde(default)]
    pub(super) state: Map<String, Value>,
}

/// Runs the `after_state_updated` of a live field of a resource's create or edit form,
/// `POST {panel}/{resource}/form-state`, and answers with what it changed in the form (see
/// [`FormState`](crate::form::FormState)). It is authorized as the page's save is, and writes
/// nothing: the policy's `create`, or its `update` of the record whose route key is `key`, within
/// the resource's query scope, and the fields' `visible_for` and `editable_for`. A key outside the
/// scope is a `404`, as is a field that the page doesn't show or that has no `after_state_updated`,
/// and a field that the user may not change is a `403`. A field of a list's items runs on the item's
/// fields, by their paths.
///
/// The route shares Precognition's throttle: a form's live changes and its live validation count
/// against one budget a user, whatever headers the request sends.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    input: ValidRequest<FormStateUpdate>,
) -> laravel::Result<Json<FormStatePatch>> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let (update, _) = input.into_parts();
    let (operation, _) = authorize_save(&**resource, &user, update.action, update.key.as_deref()).await?;
    let (_, access) = resource.schema().form_for(&user).await?;
    let patch = update_state(
        &resource.schema().form_fields(),
        &access,
        operation,
        &update.field,
        update.state,
        &user,
    )
    .await?;
    Ok(Json(patch))
}

/// Authorizes `user`'s request from the page of `resource`'s form that makes `save`, as its save is:
/// the policy's `create`, or its `update` of the record whose route key is `key`, within the
/// resource's query scope. It answers with the page's operation and, on the edit page, the record.
/// A key outside the scope, or none on the edit page, is a `404`, and a denial a `403`.
pub(super) async fn authorize_save<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    save: Save,
    key: Option<&str>,
) -> laravel::Result<(Operation, Option<crate::ErasedRecord<'static>>)> {
    match (save, key) {
        (Save::Create, _) => {
            if !resource.authorization().can_create(user).await? {
                return Err(laravel::abort(403));
            }
            Ok((Operation::Create, None))
        }
        (Save::Update, Some(key)) => {
            let owner = resource
                .authorization()
                .owner(user, crate::ResourcePage::Edit(key))
                .await?;
            Ok((Operation::Edit, Some(owner)))
        }
        (Save::Update, None) => Err(laravel::abort(404)),
    }
}

/// The live fields of a schema page's form.
pub(crate) mod pages {
    use laravel::prelude::*;
    use laravel::validation::{ValidRequest, Validate};
    use serde::Deserialize;
    use serde_json::{Map, Value};

    use crate::Panel;
    use crate::PanelId;
    use crate::form::update_state;
    use crate::page::{Page, Registered};
    use crate::schema::FormStatePatch;

    /// A live field's change in a schema page's form: the field that changed, by its name or its
    /// path in a list's items, and the form's state, by field, as the browser holds it.
    #[derive(Deserialize, Validate)]
    #[validate(anyone)]
    pub(crate) struct PageStateUpdate {
        field: String,
        #[serde(default)]
        state: Map<String, Value>,
    }

    /// Runs the `after_state_updated` of a live field of a schema page's form,
    /// `POST {panel}/{slug}/form-state`, and answers as a resource's form does (see
    /// [`store`](super::store)). It is authorized as the page's submit is, and submits nothing: the
    /// page's policy and its `authorize_submit`, whose denial is a `403` with its message, and the
    /// fields' `visible_for` and `editable_for`, on the page that edits the data that `mount` gives,
    /// or creates it. A page that doesn't submit has no such route.
    pub(crate) async fn store<P: Page, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        input: ValidRequest<PageStateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let page = panel.find_page::<P>()?;
        P::authorize(&user).await?.authorize()?;
        P::authorize_submit(&user).await?.authorize()?;
        let (update, _) = input.into_parts();
        let operation = Registered::<P>::operation(P::mount(&user).await?.is_some(), true);
        let access = page.form().access(&user).await?;
        let fields: Vec<_> = page.form().fields().collect();
        let patch = update_state(&fields, &access, operation, &update.field, update.state, &user).await?;
        Ok(Json(patch))
    }
}
