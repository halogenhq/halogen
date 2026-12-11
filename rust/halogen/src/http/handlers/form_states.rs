use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::form::update_state;
use crate::http::PanelUser;
use crate::relation_manager::Owner;
use crate::resource::{RecordPage, Resource};
use crate::schema::{FormStatePatch, Operation};
use crate::tenancy::Segments;

/// The save that a form's page makes, which a live update and a form action are authorized as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub(super) enum Save {
    Create,
    Update,
}

/// A live field's change: the save of the page the form is on, the record's route key on the edit
/// page, the field that changed, and the form's state, by field, as the browser holds it.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub(crate) struct FormStateUpdate {
    action: Save,
    #[serde(default)]
    key: Option<String>,
    field: String,
    #[serde(default)]
    state: Map<String, Value>,
}

/// Runs the `after_state_updated` of a live field of a resource's create or edit form,
/// `POST {panel}/{resource}/form-state`, and answers with what it changed in the form (see
/// [`FormState`](crate::form::FormState)). It is authorized as the page's save is, and writes
/// nothing: the policy's `create`, or its `update` of the record whose route key is `key`, within
/// the resource's query scope, and the fields' `visible_for` and `editable_for`. A key outside the
/// scope is a `404`, as is a field that the page doesn't show or that has no `after_state_updated`,
/// and a field that the user may not change is a `403`.
///
/// The route shares Precognition's throttle: a form's live changes and its live validation count
/// against one budget a user, whatever headers the request sends.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    input: ValidRequest<FormStateUpdate>,
) -> laravel::Result<Json<FormStatePatch>> {
    let resource = panel.find(&slug)?;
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
) -> laravel::Result<(Operation, Option<Owner>)> {
    match (save, key) {
        (Save::Create, _) => {
            if !resource.authorization().can_create(user).await? {
                return Err(laravel::abort(403));
            }
            Ok((Operation::Create, None))
        }
        (Save::Update, Some(key)) => {
            let owner = resource.authorization().owner(user, key, RecordPage::Edit).await?;
            Ok((Operation::Edit, Some(owner)))
        }
        (Save::Update, None) => Err(laravel::abort(404)),
    }
}
