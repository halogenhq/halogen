use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::form_states::{Save, authorize_save};
use crate::PanelId;
use crate::action::form_action::FormActionRunner;
use crate::resource::Resource;
use crate::schema::{FormActionResult, Operation, RecordActionState};
use crate::tenancy::Segments;
use crate::{ErasedRecord, Panel, PanelUser};

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub(crate) struct FormActionRun {
    action: Save,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    state: Map<String, Value>,
    // What the action's modal collected.
    #[serde(default)]
    input: Map<String, Value>,
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    input: ValidRequest<FormActionRun>,
) -> laravel::Result<Json<FormActionResult>> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let (run, _) = input.into_parts();
    let (operation, owner) = authorize_save(&**resource, &user, run.action, run.key.as_deref()).await?;
    let access = resource.schema().field_access(&user).await?;
    let fields = resource.schema().form_fields();
    let scope = match &run.key {
        Some(key) => format!("{slug}|{key}"),
        None => slug.clone(),
    };
    let result = FormActionRunner::new(resource.schema().form_actions(), &fields, &access, operation)
        .run(&user, owner.as_ref(), &action, &scope, run.state, run.input)
        .await?;
    // What it sets reaches the record with the save, so its run's event has no changes.
    resource
        .actions()
        .ran_without_changes(&user, &action, owner.as_ref(), false)
        .await?;
    Ok(Json(result))
}

pub(super) async fn states<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    operation: Operation,
    owner: Option<&ErasedRecord<'_>>,
) -> laravel::Result<BTreeMap<String, RecordActionState>> {
    let actions = resource.schema().form_actions();
    if !actions.iter().any(|action| action.runs_on_server()) {
        return Ok(BTreeMap::new());
    }
    let access = resource.schema().field_access(user).await?;
    let fields = resource.schema().form_fields();
    FormActionRunner::new(actions, &fields, &access, operation)
        .states(user, owner)
        .await
}

pub(crate) mod pages {
    use crate::PanelId;
    use crate::tenancy::Segments;
    use std::collections::BTreeMap;

    use laravel::prelude::*;
    use laravel::validation::{ValidRequest, Validate};
    use serde::Deserialize;
    use serde_json::{Map, Value};

    use crate::Panel;
    use crate::action::form_action::FormActionRunner;
    use crate::action::run::ran_on_page;
    use crate::form::FieldAccess;
    use crate::page::{AnyPage, Page, Registered};
    use crate::schema::{FormActionResult, Operation, RecordActionState};

    #[derive(Deserialize, Validate)]
    #[validate(anyone)]
    pub(crate) struct PageFormActionRun {
        #[serde(default)]
        state: Map<String, Value>,
        #[serde(default)]
        input: Map<String, Value>,
    }

    pub(crate) async fn store<P: Page, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<PageFormActionRun>,
    ) -> laravel::Result<Json<FormActionResult>> {
        let page = panel.find_page::<P>()?;
        P::authorize(&user).await?.authorize()?;
        crate::page::authorize_submit::<P>(&user).await?.authorize()?;
        let (run, _) = input.into_parts();
        let operation = Registered::<P>::operation(P::mount(&user).await?.is_some(), true);
        let access = page.form().access(&user).await?;
        let fields: Vec<_> = page.form().fields().collect();
        let result = FormActionRunner::new(page.form().actions().collect(), &fields, &access, operation)
            .run(&user, None, &action, &format!("page:{}", P::SLUG), run.state, run.input)
            .await?;
        ran_on_page(&user, page.slug(), &action).await?;
        Ok(Json(result))
    }

    pub(in crate::http::handlers) async fn states<P: Page>(
        page: &Registered<P>,
        user: &P::User,
        access: &FieldAccess,
        operation: Operation,
    ) -> laravel::Result<BTreeMap<String, RecordActionState>> {
        let fields: Vec<_> = page.form().fields().collect();
        FormActionRunner::new(page.form().actions().collect(), &fields, access, operation)
            .states(user, None)
            .await
    }
}
