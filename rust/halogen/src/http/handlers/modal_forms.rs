// What the fields of an action's modal ask the server: what a live one changes, and the options of a select. Each request
// is authorized as the action's run is, and runs nothing.

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::form_states::StateUpdate;
use crate::form::FormSpec;
use crate::form::options::{FieldOptions, OptionsQuery, form_options};
use crate::panel::AnyPanel;
use crate::resource::RunsOn;
use crate::resource::pages::refuse_read_only;
use crate::schema::{BuiltinActionName, FormStatePatch, Operation};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser, Resource};

async fn resource_form<'r, U: PanelUser>(
    resource: &'r dyn Resource<U>,
    user: &'r U,
    on: RunsOn<'r>,
    action: &'r str,
) -> laravel::Result<&'r FormSpec> {
    refuse_read_only(resource, user, action, on).await?;
    resource.actions().action_form(user, on, action).await
}

async fn state<U: PanelUser>(
    user: &U,
    form: &FormSpec,
    input: ValidRequest<StateUpdate>,
) -> laravel::Result<Json<FormStatePatch>> {
    let (update, _) = input.into_parts();
    update.answer(form, Operation::Create, user).await
}

async fn options<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    form: &FormSpec,
    field: &str,
    request: &Request,
) -> laravel::Result<Json<FieldOptions>> {
    let access = form.access(user).await?;
    let query = OptionsQuery::of(request);
    let found = form_options(panel, user, form, (&access, Operation::Create), field, query).await?;
    Ok(Json(found))
}

pub(crate) mod record_actions {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, action, field))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let resource = panel.resource_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::Record(&key), &action).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, action))): Params<Segments<(String, String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let resource = panel.resource_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::Record(&key), &action).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod resource_actions {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action, field))): Params<Segments<(String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let resource = panel.resource_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::NoRecord, &action).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let resource = panel.resource_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::NoRecord, &action).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod bulk_actions {
    use super::*;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action, field))): Params<Segments<(String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let resource = panel.list_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::Selection, &action).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let resource = panel.list_at(&user, &slug).await?;
        let form = resource_form(&*resource, &user, RunsOn::Selection, &action).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod relation_manager_actions {
    use super::*;
    use crate::relation_manager::bind_for;
    use crate::tenancy::FiveSegments;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments([slug, key, relation, related_key, action, field])): Params<Segments<[String; 6]>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let form = manager
            .actions()
            .action_form(&user, RunsOn::Record(&related_key), &action)
            .await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, related_key, action))): Params<Segments<FiveSegments>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let form = manager
            .actions()
            .action_form(&user, RunsOn::Record(&related_key), &action)
            .await?;
        state(&user, form, input).await
    }
}

pub(crate) mod relation_manager_bulk_actions {
    use super::*;
    use crate::relation_manager::bind_for;
    use crate::tenancy::FiveSegments;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action, field))): Params<Segments<FiveSegments>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let form = manager.actions().action_form(&user, RunsOn::Selection, &action).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), &action).await?;
        let form = manager.actions().action_form(&user, RunsOn::Selection, &action).await?;
        state(&user, form, input).await
    }
}

// What the options that the dialog of an export or an import asks for ask the server.
pub(crate) mod transfer_options {
    use super::*;
    use crate::dialog_options::OptionsForm;
    use crate::relation_manager::bind_for;
    use crate::resource::ResourceAbility;

    pub(crate) trait Transfer: 'static {
        const ABILITY: ResourceAbility;
        const ACTION: BuiltinActionName;

        fn form<U: PanelUser>(resource: &dyn Resource<U>) -> Option<&FormSpec>;
    }

    pub(crate) struct Exports;

    impl Transfer for Exports {
        const ABILITY: ResourceAbility = ResourceAbility::Export;
        const ACTION: BuiltinActionName = BuiltinActionName::Export;

        fn form<U: PanelUser>(resource: &dyn Resource<U>) -> Option<&FormSpec> {
            resource.exports()?.options_form().map(OptionsForm::form)
        }
    }

    pub(crate) struct Imports;

    impl Transfer for Imports {
        const ABILITY: ResourceAbility = ResourceAbility::Import;
        const ACTION: BuiltinActionName = BuiltinActionName::Import;

        // The resource's own list imports, and no lens of it does.
        fn form<U: PanelUser>(resource: &dyn Resource<U>) -> Option<&FormSpec> {
            if resource.navigation().lens().is_some() {
                return None;
            }
            resource.imports()?.importer()?.options_form().map(OptionsForm::form)
        }
    }

    async fn offered<'r, U: PanelUser, T: Transfer>(
        resource: &'r dyn Resource<U>,
        user: &U,
    ) -> laravel::Result<&'r FormSpec> {
        if !resource.authorization().can(user, T::ABILITY).await? {
            return Err(laravel::abort(403));
        }
        T::form(resource).ok_or_else(|| laravel::abort(404))
    }

    pub(crate) async fn index<U: PanelUser, I: PanelId, T: Transfer>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, field))): Params<Segments<(String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let resource = panel.list_at(&user, &slug).await?;
        let form = offered::<U, T>(&*resource, &user).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId, T: Transfer>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(slug)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let resource = panel.list_at(&user, &slug).await?;
        let form = offered::<U, T>(&*resource, &user).await?;
        state(&user, form, input).await
    }

    pub(crate) async fn index_related<U: PanelUser, I: PanelId, T: Transfer>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, field))): Params<Segments<(String, String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), T::ACTION.as_str()).await?;
        let form = offered::<U, T>(&*manager, &user).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store_related<U: PanelUser, I: PanelId, T: Transfer>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let manager = bind_for(&panel, &user, &slug, (&key, &relation), T::ACTION.as_str()).await?;
        let form = offered::<U, T>(&*manager, &user).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod page_actions {
    use super::*;
    use crate::page::PanelPage;

    pub(crate) async fn index<P: PanelPage, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments((action, field))): Params<Segments<(String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(&user).await?.authorize()?;
        let form = actions.form(&user, &action).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<P: PanelPage, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(&user).await?.authorize()?;
        let form = actions.form(&user, &action).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod user_menu_actions {
    use super::*;
    use crate::http::handlers::user_menu_actions::find;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((action, field))): Params<Segments<(String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod tenant_menu_actions {
    use super::*;
    use crate::http::handlers::tenant_menu_actions::find;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((action, field))): Params<Segments<(String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        state(&user, form, input).await
    }
}

pub(crate) mod multi_factor_provider_actions {
    use super::*;
    use crate::http::handlers::multi_factor_provider_actions::find;

    pub(crate) async fn index<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((provider, action, field))): Params<Segments<(String, String, String)>>,
        request: Request,
    ) -> laravel::Result<Json<FieldOptions>> {
        let form = find(&panel, &provider, &action)?.form_for(&user).await?;
        options(&panel, &user, form, &field, &request).await
    }

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((provider, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &provider, &action)?.form_for(&user).await?;
        state(&user, form, input).await
    }
}
