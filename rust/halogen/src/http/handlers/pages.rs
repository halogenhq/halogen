use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;

use laravel::http::HeaderMap;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::{Map, Value};

use super::resources::respond;
use super::{discussion_mail, form_action_runs, verification};
use crate::PanelId;
use crate::accounts::{confirmation, devices};
use crate::events::PageSaved;
use crate::form::options::{FieldOptions, OptionsQuery, form_option_labels, form_options, has_option_labels};
use crate::form::{Operation, StoredFiles};
use crate::http::precognition::{self, Precognition};
use crate::icon_nodes;
use crate::macro_support::{dispatch_write, written_by};
use crate::page::{
    self, AnyPage, MountedRecord, Page, Registered, Submitted, TABLE, changes, denial, mounted_record, object,
    transaction,
};
use crate::panel::AnyPanel;
use crate::render_hook;
use crate::resource::{Conflict, Write, WriteKind, starting_values};
use crate::schema::{self, PageComponent, Status};
use crate::tenancy::Segments;
use crate::version::{ExpectedVersion, VersionMissing, etag};
use crate::widgets::{Location, props};
use crate::{Notification, Panel};

pub(crate) async fn show<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    let page = panel.find_page::<P>()?;
    page::authorize::<P>(&user).await?.authorize()?;
    let (form, access) = page.form().schema_for(&user).await?;
    let submit_denial = if P::HAS_SUBMIT {
        denial(page::authorize_submit::<P>(&user).await?)
    } else {
        None
    };
    // Before `mount`, so that a save between the two is a conflict rather than lost.
    let version = if P::HAS_VERSION && submit_denial.is_none() {
        P::version(&user).await?
    } else {
        None
    };
    let mounted = P::mount(&user).await?;
    let operation = Registered::<P>::operation(mounted.is_some(), submit_denial.is_none());
    let form_actions = form_action_runs::pages::states(page, &user, &access, operation).await?;
    let title = page.heading(&user, mounted.as_ref());
    let cluster = match page.cluster() {
        Some(cluster) => Some(crate::cluster::page_props(panel.shared(), &user, cluster, page.slug(), &title).await?),
        None => None,
    };
    let places_ai_access = crate::form::places_ai_access(&form);
    let page_header = page.actions().header_for(&user).await?;
    let schema = schema::Page {
        title,
        subheading: P::subheading(&user, mounted.as_ref()),
        form,
        submit: P::HAS_SUBMIT && submit_denial.is_none(),
        submit_label: P::submit_label(&user, mounted.as_ref()),
        submit_denial,
        header_actions: page_header.actions,
        ..page.schema()
    };
    let mut nodes = icon_nodes::of(&(&schema, &page_header.states, &form_actions));
    let (record, urls) = match mounted {
        Some(data) => {
            let mut mounted = mounted_record(page.form(), operation, data, &access).await?;
            if let Some(version) = version {
                let tag = etag(page.slug(), &version.into());
                mounted.record.insert(schema::RECORD_VERSION.to_owned(), tag.into());
            }
            (Some(std::mem::take(&mut mounted.record)), mounted)
        }
        None => (None, MountedRecord::default()),
    };
    let option_labels = if has_option_labels(page.form()) {
        let start = match &record {
            Some(record) => Cow::Borrowed(record),
            None => Cow::Owned(starting_values(page.form().fields(), operation, &access)),
        };
        Some(form_option_labels(Some(&panel), &user, page.form(), &start, operation).await?)
    } else {
        None
    };
    let filters = Arc::new(());
    let (header, header_data) = props(
        panel.shared(),
        &user,
        page.header_widgets(),
        Arc::clone(&filters),
        (Location::Dashboard, None),
        &request,
    )
    .await?;
    let (footer, footer_data) = props(
        panel.shared(),
        &user,
        page.footer_widgets(),
        filters,
        (Location::Dashboard, None),
        &request,
    )
    .await?;
    let mut props = header_data
        .into_iter()
        .chain(footer_data)
        .collect::<Props>()
        .with("page", schema)
        .with("actionStates", page_header.states)
        .with("record", record)
        .with("fileUrls", urls.file_urls)
        .with("downloadUrls", urls.download_urls)
        .with("entryUrls", urls.entry_urls)
        .with("formActions", form_actions)
        .with("isProfile", panel.is_profile(TypeId::of::<P>()))
        .with("headerWidgets", header)
        .with("footerWidgets", footer);
    if let Some(details) = urls.file_details {
        props.insert("fileDetails", details);
    }
    if !panel.auth.changes_password() && panel.is_profile(TypeId::of::<P>()) {
        props.insert("withoutPasswordLogin", true);
    }
    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && panel.is_profile(TypeId::of::<P>())
    {
        let state = mfa.state(&user, panel.root_url(confirmation::PATH)).await?;
        nodes.extend(icon_nodes::of(&state));
        props.insert("multiFactorAuthentication", state);
    }
    if panel.is_profile(TypeId::of::<P>())
        && let Some(state) = devices::state(&panel, &user, &request).await?
    {
        props.insert("devices", state);
    }
    if panel.is_profile(TypeId::of::<P>())
        && let Some(state) = discussion_mail::state(&panel, &user, page.slug()).await?
    {
        props.insert("discussionMail", state);
    }
    if let Some(deletion) = &panel.auth.account_deletion
        && panel.is_profile(TypeId::of::<P>())
    {
        let url = panel.url(&format!("/{}", page.slug()));
        let state = deletion.state(&panel, &user, request.session()?, url).await?;
        props.insert("accountDeletion", state);
    }
    if places_ai_access {
        props.insert("aiAccess", crate::ai::account::own_prop(panel.shared(), &user));
    }
    if let Some(labels) = option_labels {
        props.insert("optionLabels", labels);
    }
    props.extend(page_header.badges.prop());
    props.extend(cluster.into_iter().flatten());
    let cluster_nodes = crate::cluster::icon_nodes(panel.shared(), &user, page.cluster(), page.slug());
    props.insert("iconNodes", icon_nodes::prop(nodes, cluster_nodes));
    if P::HAS_DISCUSSIONS {
        props = crate::discussions::context::page_props(panel.shared(), &user, TypeId::of::<P>(), props).await?;
    }
    let shows_table = match P::table() {
        Some(table) => table.can_view(&panel, &user).await?,
        None => false,
    };
    if shows_table {
        let (panel, user, path) = (Arc::clone(panel.shared()), user.clone(), page.slug().to_owned());
        let query_string = request.uri().query().unwrap_or_default().to_owned();
        props.insert(
            TABLE,
            inertia::lazy(async move || match P::table() {
                Some(table) => table.data(&panel, &user, &path, &query_string).await,
                None => Ok(Value::Null),
            }),
        );
    }
    render_hook::enter(PageComponent::PagesShow);
    Ok(inertia::render(PageComponent::PagesShow, props))
}

// A profile's save may have changed the email address, so the verification prompt sends a link if it shows next.
pub(crate) async fn update<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    session: Session,
    headers: HeaderMap,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    page::authorize_submit::<P>(&user).await?.authorize()?;
    // Validating isn't saving, so a save since the page opened is no conflict yet.
    let expected = if P::HAS_VERSION && Precognition::current().is_none() {
        ExpectedVersion::of_request(&headers, page.slug())
    } else {
        ExpectedVersion::Any
    };
    let transactions = panel.writes.database_transactions || expected.is_compared();
    let mut stored = StoredFiles::default();
    let submitted = transaction(
        transactions,
        Box::pin(submit(&panel, page, &user, input, expected, &mut stored)),
    )
    .await;
    stored.settle(&submitted).await;
    if Precognition::current().is_some() {
        return precognition::respond(submitted);
    }
    let url = panel.url(&format!("/{}", page.slug()));
    match submitted {
        Ok(Submitted::Conflict(conflict)) => {
            inertia::flash("conflict", conflict.flashed(page.slug()))?;
            Ok(Redirect::back().into_response())
        }
        Ok(Submitted::Saved(result)) => {
            let (notification, redirect) = result.into_visit(&*panel)?;
            if panel.auth.verification.is_some() && panel.is_profile(TypeId::of::<P>()) {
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

async fn submit<P: Page>(
    panel: &AnyPanel<P::User>,
    page: &Registered<P>,
    user: &P::User,
    input: Map<String, Value>,
    expected: ExpectedVersion,
    stored: &mut StoredFiles,
) -> laravel::Result<Submitted> {
    let current = match expected {
        ExpectedVersion::Any => None,
        _ => P::version(user).await?.map(Value::from),
    };
    let data = P::mount(user).await?;
    // A page without data showed no version to name.
    if data.is_some() && current.is_some() && expected == ExpectedVersion::Missing {
        return Err(VersionMissing::error());
    }
    let overtaken = current.filter(|current| !expected.allows(current));
    let mounted = match (data, overtaken) {
        (Some(data), Some(version)) => {
            let access = page.form().access(user).await?;
            let theirs = mounted_record(page.form(), Operation::Edit, data, &access)
                .await?
                .record;
            return Ok(Submitted::Conflict(Conflict::new(theirs, version)));
        }
        (Some(data), None) => Some(object(serde_json::to_value(&data)?)?),
        (None, _) => None,
    };
    let write = Write::unversioned(WriteKind::Form, input).asking(Precognition::current());
    let (data, files) = page.validate(panel, user, write, mounted.clone()).await?;
    *stored = files;
    let changes = match serde_json::to_value(&data)? {
        Value::Object(submitted) => changes(page.form(), mounted.as_ref(), &submitted),
        _ => Vec::new(),
    };
    let result = P::submit(user, data).await?;
    if !changes.is_empty() {
        let (panel, actor, origin) = written_by(user)?;
        dispatch_write(PageSaved {
            panel,
            page: page.slug().to_owned(),
            actor,
            origin,
            changes,
        })
        .await?;
    }
    Ok(Submitted::Saved(Box::new(result)))
}

// Under the page's `authorize_submit` too, since a read-only form never searches.
pub(crate) async fn options<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(field)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Json<FieldOptions>> {
    let page = panel.find_page::<P>()?;
    page::authorize::<P>(&user).await?.authorize()?;
    page::authorize_submit::<P>(&user).await?.authorize()?;
    let access = page.form().access(&user).await?;
    let operation = Registered::<P>::operation(P::mount(&user).await?.is_some(), true);
    let query = OptionsQuery::of(&request);
    let found = form_options(&panel, &user, page.form(), (&access, operation), &field, query).await?;
    Ok(Json(found))
}
