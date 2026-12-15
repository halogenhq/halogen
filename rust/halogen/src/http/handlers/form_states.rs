use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::PanelId;
use crate::form::update_state;
use crate::resource::Resource;
use crate::schema::{FormStatePatch, Operation};
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub(super) enum Save {
    Create,
    Update,
}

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

// Shares Precognition's throttle: live changes and live validation count against one budget a user, whatever headers
// the request sends.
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

    #[derive(Deserialize, Validate)]
    #[validate(anyone)]
    pub(crate) struct PageStateUpdate {
        field: String,
        #[serde(default)]
        state: Map<String, Value>,
    }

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
