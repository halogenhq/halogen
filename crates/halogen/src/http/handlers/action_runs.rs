use std::sync::Arc;

use laravel::inertia::{self, Prop};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::PanelUser;
use crate::http::precognition::{self, Precognition};
use crate::schema::Status;
use crate::{ActionResult, Notification, Panel, Resource};

/// Runs a record action, `POST {panel}/{resource}/{key}/actions/{action}`, with the modal's input as
/// the JSON body, then shows the action's toast and goes where it leads, or back. A redirect to the
/// list that the request came from, such as after a delete from one of its rows, keeps the list's
/// search, filters and page. The action's name may be a footer action's, after its parent's, as
/// `publish.schedule-post`.
///
/// A request for an action that the record doesn't offer the user is a `403`: the page never sends
/// one. An error of the action's own `handle`, such as `laravel::abort_with(409, "..")`, shows its
/// message as a danger toast on the page instead. An unknown action or record stays a `404`, and
/// invalid input a `422` with the fields' errors, as is a modal's relationship select that chooses a
/// record outside the related resource's scope. A run over the action's rate limit is a `429` with
/// the toast that tells when to try again.
///
/// A Precognition request (D29), from a wizard's "Next" or before a footer action opens, is
/// authorized as the run is, validates the input, and runs nothing: it answers `204` when the input
/// is valid, and as the run would otherwise.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key, action)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let input: Map<String, Value> = request.json()?;
    let resource = panel.find(&slug)?;
    let related = panel.related_resources(&**resource);
    let ran = resource
        .run_action(&user, &key, &action, input, &related, panel.database_transactions)
        .await;
    if Precognition::current().is_some() {
        return precognition::respond(ran);
    }
    match ran {
        Ok(ActionResult { notification, redirect }) => {
            if let Some(notification) = notification {
                notification.send()?;
            }
            let referer = request.header("referer");
            Ok(redirect
                .map_or_else(Redirect::back, |to| Redirect::to(keep_list_query(to, referer)))
                .into_response())
        }
        Err(error)
            if error.status().is_client_error()
                && ![
                    StatusCode::FORBIDDEN,
                    StatusCode::NOT_FOUND,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    StatusCode::TOO_MANY_REQUESTS,
                ]
                .contains(&error.status()) =>
        {
            Notification::new(error.to_string()).status(Status::Danger).send()?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => Err(error),
    }
}

/// The `actionModal` prop of the pages that run record actions, the list and the record's edit and
/// View pages: what the modal of the action that the query string's `action` names shows of the
/// record whose route key is its `record` (see [`Resource::action_modal`]). The page asks for it, as
/// an optional prop that a partial reload names, when a modal that shows the record opens. A footer
/// action's modal reads its parent's input from `input`, as JSON.
pub(super) fn modal_prop<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    query: &str,
) -> Prop {
    let (mut action, mut key, mut input) = (None, None, None);
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        match &*name {
            "action" => action = Some(value.into_owned()),
            "record" => key = Some(value.into_owned()),
            "input" => input = Some(value.into_owned()),
            _ => {}
        }
    }
    let (panel, user, resource) = (panel.clone(), user.clone(), Arc::clone(resource));
    inertia::optional(async move || {
        let (Some(action), Some(key)) = (action, key) else {
            return Err(laravel::abort(404));
        };
        let input = input
            .map(|input| serde_json::from_str::<Map<String, Value>>(&input))
            .transpose()
            .map_err(|_| laravel::abort(400))?;
        let related = panel.related_resources(&*resource);
        resource.action_modal(&user, &key, &action, input, &related).await
    })
}

/// `to`, with the query string of `referer` when both are the same page, such as the list, ignoring
/// the origin, which the application's URL may not share with the request's. The redirect keeps
/// `to`'s own path, so a forged `Referer` can't lead elsewhere.
fn keep_list_query(to: String, referer: Option<&str>) -> String {
    let Some((path, query)) = referer.and_then(|referer| path_and_query(referer).split_once('?')) else {
        return to;
    };
    match path == path_and_query(&to) && !query.is_empty() {
        true => format!("{to}?{query}"),
        false => to,
    }
}

/// A URL's path and query, without its scheme, host and fragment.
fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("", |start| &rest[start..]),
        None => url,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redirect_to_the_list_keeps_the_query_of_the_list_it_came_from() {
        let list = || "http://localhost/admin/posts".to_owned();
        let kept = |referer: &str| keep_list_query(list(), Some(referer));
        assert_eq!(
            kept("http://localhost/admin/posts?page=2"),
            format!("{}?page=2", list())
        );
        assert_eq!(
            kept("https://app.test/admin/posts?search=a#top"),
            format!("{}?search=a", list())
        );
        assert_eq!(kept("/admin/posts?search=a"), format!("{}?search=a", list()));
        for referer in [
            "http://localhost/admin/posts",
            "http://localhost/admin/posts?",
            "http://localhost/admin/posts/1/edit?tab=2",
            "http://localhost/admin/posts-archive?page=2",
            "http://localhost?admin/posts",
        ] {
            assert_eq!(kept(referer), list(), "{referer}");
        }
        assert_eq!(keep_list_query(list(), None), list());
    }
}
