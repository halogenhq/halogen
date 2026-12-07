use std::any::TypeId;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::{Map, Value};

use super::resources::respond;
use super::{form_action_runs, verification};
use crate::form::file_urls;
use crate::http::precognition::{self, Precognition};
use crate::page::{Page, Registered, TABLE};
use crate::schema::{self, PageComponent, Status};
use crate::widgets::{Location, props};
use crate::{ActionResult, Notification, Panel};

/// A schema page, `GET {panel}/{slug}`, under the page's policy: its form as the user may see it, the
/// header actions that the user may run, and the data that `mount` gives it as the record, with only
/// the form's fields other than passwords and the states of its entries, and without the fields
/// hidden from the user, with the URLs of the files that its file fields hold.
///
/// Its heading is the page's `title` and `subheading` for the user and the data. A user whom
/// `authorize_submit` denies sees the form read-only, under the denial's message. The widgets that the
/// user may see load after the page, and its table under the form reads its own query, `table[..]`,
/// which a partial reload of `table` asks for alone.
pub async fn show<P: Page>(
    panel: Inject<Panel<P::User>>,
    Authenticated(user): Authenticated<P::User>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    let query_string = request.uri().query().unwrap_or_default().to_owned();
    let (form, access) = page.form().schema_for(&user).await?;
    let mounted = P::mount(&user).await?;
    let submit_denial = match P::HAS_SUBMIT {
        true => denial(P::authorize_submit(&user).await?),
        false => None,
    };
    let operation = Registered::<P>::operation(mounted.is_some(), submit_denial.is_none());
    let form_actions = form_action_runs::pages::states(page, &user, &access, operation).await?;
    let schema = schema::Page {
        title: P::title(&user, mounted.as_ref()),
        subheading: P::subheading(&user, mounted.as_ref()),
        form,
        has_submit: P::HAS_SUBMIT && submit_denial.is_none(),
        submit_denial,
        header_actions: page.actions().to_schema_for(&user).await?,
        ..page.schema()
    };
    let (record, file_urls, entry_urls) = match mounted {
        Some(data) => {
            let attributes = object(serde_json::to_value(&data)?)?;
            let entries = page.form().entry_states(operation, &data, &attributes)?;
            let fields: Vec<&str> = page
                .form()
                .fields()
                .filter(|field| !field.is_password())
                .map(|field| field.name())
                .collect();
            let shown = attributes
                .into_iter()
                .filter(|(name, _)| fields.contains(&name.as_str()))
                .collect();
            let mut record = object(page.form().format_states(Value::Object(shown))?)?;
            record.extend(entries.values);
            access.hide_in(&mut record);
            let urls = file_urls(page.form().fields(), &Value::Object(record.clone()), true).await?;
            (Some(record), urls, entries.urls)
        }
        None => (None, Map::new(), Default::default()),
    };
    let filters = Arc::new(());
    let (header, header_data) = props(
        &panel,
        &user,
        page.header_widgets(),
        Arc::clone(&filters),
        Location::Dashboard,
        &query_string,
    )
    .await?;
    let (footer, footer_data) = props(
        &panel,
        &user,
        page.footer_widgets(),
        filters,
        Location::Dashboard,
        &query_string,
    )
    .await?;
    let mut props = header_data
        .into_iter()
        .chain(footer_data)
        .collect::<Props>()
        .with("page", schema)
        .with("record", record)
        .with("fileUrls", file_urls)
        .with("entryUrls", entry_urls)
        .with("formActions", form_actions)
        .with("isProfile", panel.is_profile(TypeId::of::<P>()))
        .with("headerWidgets", header)
        .with("footerWidgets", footer);
    if P::table().is_some() {
        let (panel, user) = (Arc::new((*panel).clone()), user.clone());
        props.insert(
            TABLE,
            inertia::lazy(async move || match P::table() {
                Some(table) => table.data(&panel, &user, P::SLUG, &query_string).await,
                None => Ok(Value::Null),
            }),
        );
    }
    Ok(inertia::render(PageComponent::PagesShow, props).without_ssr())
}

/// Submits a schema page's form, `PATCH {panel}/{slug}`, under the page's policy and its
/// `authorize_submit`, whose denial is a `403` with its message, to its `submit` with the data that
/// the fields' rules validated, in the panel's database transaction when it has one, then shows its
/// toast and goes where it leads, or back to the page. A Precognition request validates the input and
/// submits nothing (D29).
///
/// A save of the user's [`profile`](Panel::profile) may have changed their email address, so with
/// [`email_verification`](Panel::email_verification), the prompt sends a link if it shows next.
pub async fn update<P: Page>(
    panel: Inject<Panel<P::User>>,
    Authenticated(user): Authenticated<P::User>,
    session: Session,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    P::authorize_submit(&user).await?.authorize()?;
    let submitted = P::transaction(panel.database_transactions, Box::pin(submit(page, &user, input))).await;
    if Precognition::current().is_some() {
        return precognition::respond(submitted);
    }
    let url = panel.url(&format!("/{}", P::SLUG));
    match submitted {
        Ok(result) => {
            let (notification, redirect) = result.into_visit(&*panel)?;
            if panel.verification.is_some() && panel.is_profile(TypeId::of::<P>()) {
                session.put(verification::SEND_LINK, true);
            }
            notification
                .unwrap_or_else(|| Notification::new(panel.trans("resources.saved", &[])).status(Status::Success))
                .send()?;
            Ok(Redirect::to(redirect.unwrap_or(url)).into_response())
        }
        // A check of the current password that ran out of guesses has flashed when to try again.
        Err(error) if error.status() == StatusCode::TOO_MANY_REQUESTS => Err(error),
        Err(error) => respond(&panel, Err::<(), _>(error), String::new(), |()| Redirect::back()),
    }
}

/// Validates `input` against the page's form, starting from the data that `mount` gives, and hands
/// the data to the page's `submit`, which commits the files that the form uploaded once it succeeds.
async fn submit<P: Page>(
    page: &Registered<P>,
    user: &P::User,
    input: Map<String, Value>,
) -> laravel::Result<ActionResult> {
    let mounted = match P::mount(user).await? {
        Some(data) => Some(object(serde_json::to_value(&data)?)?),
        None => None,
    };
    let (data, files) = page.validate(user, input, mounted).await?;
    files.settle(P::submit(user, data).await).await
}

/// The message of `access`'s denial, which the page shows above its read-only form.
fn denial(access: Access) -> Option<String> {
    access.authorize().err().map(|error| error.to_string())
}

/// A page's data as a JSON object, which a struct that derives `halogen::Input` always is.
fn object(value: Value) -> laravel::Result<Map<String, Value>> {
    match value {
        Value::Object(object) => Ok(object),
        _ => Err(laravel::Error::msg("a page's data must serialize to a JSON object")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_denial_shows_its_own_message() {
        assert_eq!(denial(Access::allow()), None);
        assert_eq!(
            denial(Access::deny("Only editors change the settings.")).as_deref(),
            Some("Only editors change the settings."),
        );
    }
}
