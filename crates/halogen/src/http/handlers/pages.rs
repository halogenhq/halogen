use std::any::TypeId;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::{Map, Value};

use super::resources::respond;
use super::{form_action_runs, verification};
use crate::form::file_urls;
use crate::http::precognition::{self, Precognition};
use crate::page::{Page, Registered};
use crate::schema::{self, PageComponent, Status};
use crate::{ActionResult, Notification, Panel};

/// A schema page, `GET {panel}/{slug}`, under the page's policy: its form as the user may see it, the
/// header actions that the user may run, and the data that `mount` gives it as the record, with only
/// the form's fields other than passwords and the states of its entries, and without the fields
/// hidden from the user, with the URLs of the files that its file fields hold.
pub async fn show<P: Page>(
    panel: Inject<Panel<P::User>>,
    Authenticated(user): Authenticated<P::User>,
) -> laravel::Result<inertia::Page> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    let (form, access) = page.form().schema_for(&user).await?;
    let mounted = P::mount(&user).await?;
    let operation = Registered::<P>::operation(mounted.is_some());
    let form_actions = form_action_runs::pages::states(page, &user, &access, operation).await?;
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
    let schema = schema::Page {
        form,
        header_actions: page.actions().to_schema_for(&user).await?,
        ..page.schema()
    };
    Ok(inertia::render(
        PageComponent::PagesShow,
        props! {
            page => schema,
            record => record,
            fileUrls => file_urls,
            entryUrls => entry_urls,
            formActions => form_actions,
            isProfile => panel.is_profile(TypeId::of::<P>()),
        },
    )
    .without_ssr())
}

/// Submits a schema page's form, `PATCH {panel}/{slug}`, under the page's policy, to its `submit`
/// with the data that the fields' rules validated, then shows its toast and goes where it leads, or
/// back to the page. A Precognition request validates the input and submits nothing (D29).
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
    let submitted = submit(page, &user, input).await;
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

/// A page's data as a JSON object, which a struct that derives `halogen::Input` always is.
fn object(value: Value) -> laravel::Result<Map<String, Value>> {
    match value {
        Value::Object(object) => Ok(object),
        _ => Err(laravel::Error::msg("a page's data must serialize to a JSON object")),
    }
}
