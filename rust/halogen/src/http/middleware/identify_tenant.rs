use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use super::request_user;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) struct IdentifyTenant<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for IdentifyTenant<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            let panel = &self.0;
            let Some(members) = panel.tenancy.members() else {
                return Ok(next.run(request).await);
            };
            panel.tenancy.routing(panel.root_url(""), &panel.path).enter();
            let has_tenant = request
                .current_route()
                .is_some_and(|route| route.param("tenant").is_some());
            if has_tenant {
                let user = request_user::<U>(&request).await?.ok_or_else(|| laravel::abort(404))?;
                members.identify(&mut request, &user, panel.tenancy.attribute()).await?;
            }
            Ok(next.run(request).await)
        })
    }
}
