use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Panel;
use crate::form::update_state;
use crate::http::PanelUser;
use crate::resource::RecordPage;
use crate::schema::{FormStatePatch, Operation};

/// The save that a form's page makes, which a live update is authorized as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
enum Save {
    Create,
    Update,
}

/// A live field's change: the save of the page the form is on, the record's route key on the edit
/// page, the field that changed, and the form's state, by field, as the browser holds it.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct FormStateUpdate {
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
/// the resource's query scope, and the fields' `visible_to` and `editable_by`. A key outside the
/// scope is a `404`, as is a field that the page doesn't show or that has no `after_state_updated`,
/// and a field that the user may not change is a `403`.
///
/// The route shares Precognition's throttle: a form's live changes and its live validation count
/// against one budget a user, whatever headers the request sends.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    input: ValidRequest<FormStateUpdate>,
) -> laravel::Result<Json<FormStatePatch>> {
    let resource = panel.find(&slug)?;
    let (update, _) = input.into_parts();
    let operation = match (update.action, update.key.as_deref()) {
        (Save::Create, _) => {
            if !resource.can_create(&user).await? {
                return Err(laravel::abort(403));
            }
            Operation::Create
        }
        (Save::Update, Some(key)) => {
            resource.owner(&user, key, RecordPage::Edit).await?;
            Operation::Edit
        }
        (Save::Update, None) => return Err(laravel::abort(404)),
    };
    let (_, access) = resource.form_for(&user).await?;
    let patch = update_state(
        &resource.form_fields(),
        &access,
        operation,
        &update.field,
        update.state,
        &user,
    )
    .await?;
    Ok(Json(patch))
}
