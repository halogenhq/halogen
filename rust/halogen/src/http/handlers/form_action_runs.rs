use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::{ValidRequest, Validate};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::form_states::{Save, authorize_save};
use crate::Panel;
use crate::PanelId;
use crate::action::form_action::FormActionRunner;
use crate::http::PanelUser;
use crate::resource::Resource;
use crate::schema::{FormActionResult, Operation, RecordActionState};
use crate::tenancy::Segments;

/// A run of a form action: the save of the page the form is on, the record's route key on the edit
/// page, and the form's state, by field, as the browser holds it.
#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub(crate) struct FormActionRun {
    action: Save,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    state: Map<String, Value>,
}

/// Runs a form action of a resource's create or edit form, `POST {panel}/{resource}/form-actions/{action}`
/// (see [`FormAction`](crate::action::FormAction)), and answers with what it changed in the form, its
/// toast and its redirect, which the page shows. It writes nothing of the form itself: it is
/// authorized as the page's save is, the policy's `create`, or its `update` of the record whose route
/// key is `key` within the resource's query scope, then as the page shows the action. A key outside the
/// scope is a `404`, as is an action that the page doesn't show, and a hidden, disabled or denied
/// action a `403`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, action))): Params<Segments<(String, String)>>,
    input: ValidRequest<FormActionRun>,
) -> laravel::Result<Json<FormActionResult>> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let (run, _) = input.into_parts();
    let (operation, owner) = authorize_save(&**resource, &user, run.action, run.key.as_deref()).await?;
    let (_, access) = resource.schema().form_for(&user).await?;
    let fields = resource.schema().form_fields();
    let scope = match &run.key {
        Some(key) => format!("{slug}|{key}"),
        None => slug.clone(),
    };
    let result = FormActionRunner::new(resource.schema().form_actions(), &fields, &access, operation)
        .run(&user, owner.as_ref(), &action, &scope, run.state)
        .await?;
    Ok(Json(result))
}

/// What each form action of `resource` that runs on the server is for `user` on `operation`'s page, by
/// name, which the page receives as `formActions`: on the edit page, for the record whose route key is
/// `key`. A resource whose form has none reads nothing.
pub(super) async fn states<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    operation: Operation,
    key: Option<&str>,
) -> laravel::Result<BTreeMap<String, RecordActionState>> {
    let actions = resource.schema().form_actions();
    if !actions.iter().any(|action| action.runs_on_server()) {
        return Ok(BTreeMap::new());
    }
    let owner = match key {
        Some(key) => Some(
            resource
                .authorization()
                .owner(user, crate::ResourcePage::Edit(key))
                .await?,
        ),
        None => None,
    };
    let (_, access) = resource.schema().form_for(user).await?;
    let fields = resource.schema().form_fields();
    FormActionRunner::new(actions, &fields, &access, operation)
        .states(user, owner.as_ref())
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
    use crate::form::FieldAccess;
    use crate::page::{Page, Registered};
    use crate::schema::{FormActionResult, Operation, RecordActionState};

    /// The form's state, by field, as the browser holds it, which a run of a schema page's form action
    /// sends.
    #[derive(Deserialize, Validate)]
    #[validate(anyone)]
    pub(crate) struct PageFormActionRun {
        #[serde(default)]
        state: Map<String, Value>,
    }

    /// Runs a form action of a schema page's form, `POST {panel}/{slug}/form-actions/{action}`, under
    /// the page's policy and its `authorize_submit`, whose denial is a `403` with its message, and answers
    /// as a resource's form does (see [`store`](super::store)). A page that doesn't submit shows its form
    /// read-only, which runs no form action.
    pub(crate) async fn store<P: Page, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<PageFormActionRun>,
    ) -> laravel::Result<Json<FormActionResult>> {
        let page = panel.find_page::<P>()?;
        P::authorize(&user).await?.authorize()?;
        P::authorize_submit(&user).await?.authorize()?;
        let (run, _) = input.into_parts();
        let operation = Registered::<P>::operation(P::mount(&user).await?.is_some(), true);
        let access = page.form().access(&user).await?;
        let fields: Vec<_> = page.form().fields().collect();
        let result = FormActionRunner::new(page.form().actions().collect(), &fields, &access, operation)
            .run(&user, None, &action, &format!("page:{}", P::SLUG), run.state)
            .await?;
        Ok(Json(result))
    }

    /// What each form action of the page `P`'s form that runs on the server is for `user` on
    /// `operation`'s page, by name, which the page receives as `formActions`.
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
