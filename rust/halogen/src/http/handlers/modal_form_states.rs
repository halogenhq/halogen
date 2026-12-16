// A live field of an action's modal: each request is authorized as the action's run is, and runs nothing.

use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::form_states::StateUpdate;
use crate::resource::RunsOn;
use crate::resource::pages::refuse_read_only;
use crate::schema::{FormStatePatch, Operation};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

async fn of_resource<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    slug: &str,
    on: RunsOn<'_>,
    action: &str,
    update: StateUpdate,
) -> laravel::Result<Json<FormStatePatch>> {
    let resource = panel.resource_at(user, slug).await?;
    refuse_read_only(&*resource, user, action, on).await?;
    let form = resource.actions().action_form(user, on, action).await?;
    update.answer(form, Operation::Create, user).await
}

pub(crate) mod record_actions {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, action))): Params<Segments<(String, String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let (update, _) = input.into_parts();
        of_resource(&panel, &user, &slug, RunsOn::Record(&key), &action, update).await
    }
}

pub(crate) mod resource_actions {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let (update, _) = input.into_parts();
        of_resource(&panel, &user, &slug, RunsOn::NoRecord, &action, update).await
    }
}

pub(crate) mod bulk_actions {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let (update, _) = input.into_parts();
        of_resource(&panel, &user, &slug, RunsOn::Selection, &action, update).await
    }
}

pub(crate) mod relation_manager_actions {
    use super::*;
    use crate::relation_manager::bind;
    use crate::tenancy::FiveSegments;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, related_key, action))): Params<Segments<FiveSegments>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let on = RunsOn::Record(&related_key);
        let form = manager.actions().action_form(&user, on, &action).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}

pub(crate) mod relation_manager_bulk_actions {
    use super::*;
    use crate::relation_manager::bind;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, action))): Params<Segments<(String, String, String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let on = RunsOn::Selection;
        let form = manager.actions().action_form(&user, on, &action).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}

pub(crate) mod page_actions {
    use super::*;
    use crate::page::PanelPage;

    pub(crate) async fn store<P: PanelPage, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(&user).await?.authorize()?;
        let form = actions.form(&user, &action).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}

pub(crate) mod user_menu_actions {
    use super::*;
    use crate::http::handlers::user_menu_actions::find;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}

pub(crate) mod tenant_menu_actions {
    use super::*;
    use crate::http::handlers::tenant_menu_actions::find;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(action)): Params<Segments<String>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &action)?.form_for(&user).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}

pub(crate) mod multi_factor_provider_actions {
    use super::*;
    use crate::http::handlers::multi_factor_provider_actions::find;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((provider, action))): Params<Segments<(String, String)>>,
        input: ValidRequest<StateUpdate>,
    ) -> laravel::Result<Json<FormStatePatch>> {
        let form = find(&panel, &provider, &action)?.form_for(&user).await?;
        input.into_parts().0.answer(form, Operation::Create, &user).await
    }
}
