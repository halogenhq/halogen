use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use laravel::session::Session;
use serde_json::{Map, Value};

use super::field_options::{parent, search};
use super::resources::respond;
use super::{form_action_runs, verification};
use crate::PanelId;
use crate::action::Input;
use crate::form::options::{form_option_labels, form_options, related_models};
use crate::form::{FieldAccess, Form, Operation, StoredFiles, file_urls};
use crate::http::precognition::{self, Precognition};
use crate::page::{AnyPage, Page, Registered, TABLE, transaction};
use crate::panel::AnyPanel;
use crate::schema::{self, PageComponent, SelectOption, Status};
use crate::tenancy::Segments;
use crate::widgets::{Location, props};
use crate::{ActionResult, Notification, Panel};

/// A schema page, `GET {panel}/{slug}`, or `GET {panel}/{tenant}/{slug}` in a panel with tenants, where
/// only the page that registers a tenant answers outside one, under the page's policy, which decides
/// who may register a tenant or edit the current one: its form as the user may see it, the
/// header actions that the user may run, and the data that `mount` gives it as the record, with only
/// the form's fields other than passwords and the states of its entries, and without the fields
/// hidden from the user, with the URLs of the files that its file fields hold.
///
/// Its heading is the page's `title` and `subheading` for the user and the data. A page of a cluster
/// starts its breadcrumbs with the cluster's and shows the cluster's sub-navigation. A user whom
/// `authorize_submit` denies sees the form read-only, under the denial's message. The labels of the
/// records that its relationship selects hold come as `optionLabels`. The widgets that the user may
/// see load after the page, and its table under the form reads its own query, `table[..]`, which a
/// partial reload of `table` asks for alone. A resource's table shows to the users whom the resource
/// lets list its records, as a table widget does, and the page leaves it out for anyone else.
pub(crate) async fn show<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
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
    let title = page.heading(&user, mounted.as_ref());
    let cluster = match page.cluster() {
        Some(cluster) => Some(crate::cluster::page_props(&panel, &user, cluster, page.slug(), &title).await?),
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
    let (record, file_urls, entry_urls) = match mounted {
        Some(data) => {
            let (record, file_urls, entry_urls) = mounted_record(page.form(), operation, data, &access).await?;
            (Some(record), file_urls, entry_urls)
        }
        None => (None, Map::new(), Default::default()),
    };
    let option_labels = match &record {
        Some(record) if !related_models(page.form()).is_empty() => {
            Some(form_option_labels(&panel, &user, page.form(), record).await?)
        }
        _ => None,
    };
    let filters = Arc::new(());
    let (header, header_data) = props(
        &panel,
        &user,
        page.header_widgets(),
        Arc::clone(&filters),
        (Location::Dashboard, None),
        &query_string,
    )
    .await?;
    let (footer, footer_data) = props(
        &panel,
        &user,
        page.footer_widgets(),
        filters,
        (Location::Dashboard, None),
        &query_string,
    )
    .await?;
    let mut props = header_data
        .into_iter()
        .chain(footer_data)
        .collect::<Props>()
        .with("page", schema)
        .with("actionStates", page_header.states)
        .with("record", record)
        .with("fileUrls", file_urls)
        .with("entryUrls", entry_urls)
        .with("formActions", form_actions)
        .with("isProfile", panel.is_profile(TypeId::of::<P>()))
        .with("headerWidgets", header)
        .with("footerWidgets", footer);
    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && panel.is_profile(TypeId::of::<P>())
    {
        props.insert("multiFactorAuthentication", mfa.state(&user).await?);
    }
    if places_ai_access {
        props.insert("aiAccess", crate::ai::account::own_prop(&panel, &user));
    }
    if let Some(labels) = option_labels {
        props.insert("optionLabels", labels);
    }
    props.extend(cluster.into_iter().flatten());
    if P::HAS_DISCUSSIONS {
        props = crate::discussions::context::page_props(&panel, &user, TypeId::of::<P>(), props).await?;
    }
    let shows_table = match P::table() {
        Some(table) => table.can_view(&panel, &user).await?,
        None => false,
    };
    if shows_table {
        let (panel, user, path) = (Arc::new((*panel).clone()), user.clone(), page.slug().to_owned());
        props.insert(
            TABLE,
            inertia::lazy(async move || match P::table() {
                Some(table) => table.data(&panel, &user, &path, &query_string).await,
                None => Ok(Value::Null),
            }),
        );
    }
    Ok(inertia::render(PageComponent::PagesShow, props).without_ssr())
}

/// Submits a schema page's form, `PATCH {panel}/{slug}` or under the request's tenant, under the page's policy and its
/// `authorize_submit`, whose denial is a `403` with its message, to its `submit` with the data that
/// the fields' rules validated, in the panel's database transaction when it has one, then shows its
/// toast and goes where it leads, or back to the page. A Precognition request validates the input and
/// submits nothing (D29).
///
/// A save of the user's [`profile`](Panel::profile) may have changed their email address, so with
/// [`email_verification`](Panel::email_verification), the prompt sends a link if it shows next. The
/// page that registers a tenant leads where its `submit` goes, as the new tenant's home that
/// [`tenancy::url`](crate::tenancy::url) gives.
pub(crate) async fn update<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    session: Session,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    P::authorize_submit(&user).await?.authorize()?;
    let mut stored = None;
    let submitted = transaction(
        panel.writes.database_transactions,
        Box::pin(submit(&panel, page, &user, input, &mut stored)),
    )
    .await;
    settle(stored, has_committed(&submitted)).await?;
    if Precognition::current().is_some() {
        return precognition::respond(submitted);
    }
    let url = panel.url(&format!("/{}", page.slug()));
    match submitted {
        Ok(result) => {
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

/// Validates `input` against the page's form, starting from the data that `mount` gives, and hands
/// the data to the page's `submit`, keeping the files that the form uploaded in `stored` for
/// [`settle`] once the save's transaction ends.
async fn submit<P: Page>(
    panel: &AnyPanel<P::User>,
    page: &Registered<P>,
    user: &P::User,
    input: Map<String, Value>,
    stored: &mut Option<StoredFiles>,
) -> laravel::Result<ActionResult> {
    let mounted = match P::mount(user).await? {
        Some(data) => Some(object(serde_json::to_value(&data)?)?),
        None => None,
    };
    let (data, files) = page.validate(panel, user, input, mounted).await?;
    *stored = Some(files);
    P::submit(user, data).await
}

/// Settles the files that a save kept in `stored` once its transaction has ended: commits them,
/// which deletes the uploads and the files the record no longer holds, when it `committed`, or else
/// deletes the copies it stored, as a rollback or a failed `COMMIT` left no row that holds them.
async fn settle(stored: Option<StoredFiles>, committed: bool) -> laravel::Result<()> {
    let Some(files) = stored else {
        return Ok(());
    };
    if committed {
        return files.commit().await;
    }
    files.discard().await;
    Ok(())
}

/// Whether a save whose transaction ended with `outcome` wrote its rows: it succeeded, or it
/// committed and the work that waited for the commit failed.
fn has_committed<T>(outcome: &laravel::Result<T>) -> bool {
    match outcome {
        Ok(_) => true,
        Err(error) => error.is::<laravel::db::AfterCommitError>(),
    }
}

/// The options of a select of a schema page's form that loads them, `GET {panel}/{slug}/fields/{field}/options`,
/// which answers `[{ "value", "label" }]` under the page's policy and its `authorize_submit`, since a
/// read-only form never searches:
///
/// - a relationship select's are the records of its related model's resource that its search finds,
///   `?search=ann`, within that resource's query scope, for a user whom it allows to `view_any`;
/// - a select whose options follow other fields gets them for their values: `?parent=3`, or
///   `?parent[]=3&parent[]=en` for several, in order.
///
/// A select in a list's items is at its path in the form, as `speakers.track`. A field hidden from
/// the user, or one they may not change, is a `403`, and any other field a `404`.
pub(crate) async fn options<P: Page, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(field)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let page = panel.find_page::<P>()?;
    P::authorize(&user).await?.authorize()?;
    P::authorize_submit(&user).await?.authorize()?;
    let access = page.form().access(&user).await?;
    let search = search(&request);
    let options = form_options(
        &panel,
        &user,
        page.form(),
        &access,
        &field,
        search.as_deref(),
        parent(&request),
    )
    .await?;
    Ok(Json(options))
}

/// What a page's form shows of `data`, its mounted data: the form's fields other than passwords,
/// with the states of its entries and without the fields hidden from the user, then the URLs of the
/// files that its file fields hold and the URLs of its entries.
async fn mounted_record<D: Input>(
    form: &Form<D>,
    operation: Operation,
    data: D,
    access: &FieldAccess,
) -> laravel::Result<(Map<String, Value>, Map<String, Value>, BTreeMap<String, String>)> {
    let attributes = object(serde_json::to_value(&data)?)?;
    let entries = form.entry_states(operation, &data, &attributes)?;
    let fields: Vec<&str> = form
        .fields()
        .filter(|field| !field.is_password())
        .map(|field| field.name())
        .collect();
    let shown = attributes
        .into_iter()
        .filter(|(name, _)| fields.contains(&name.as_str()))
        .collect();
    let mut record = object(form.format_states(Value::Object(shown))?)?;
    record.extend(entries.values);
    access.hide_in(&mut record);
    let urls = file_urls(form.fields(), &Value::Object(record.clone()), true).await?;
    Ok((record, urls, entries.urls))
}

/// The pages of one record of a resource, which its sub-navigation lists and
/// [`relation_pages`](super::relation_pages) routes to.
pub(crate) mod record {
    use super::*;
    use crate::http::PanelUser;
    use crate::page::{RecordFrame, RecordPage, RegisteredRecordPage, record_page_path};
    use crate::{ModelResource, Resource};

    type User<P> = <<P as RecordPage>::Resource as ModelResource>::User;
    type Model<P> = <<P as RecordPage>::Resource as ModelResource>::Model;

    /// A record page, `GET {panel}/{resource}/{key}/{slug}`, under its `authorize`: its form as the
    /// user may see it, with the data that `mount` reads from `record`, read-only when it has no
    /// `submit` or its `authorize_submit` denies the user, under the denial's message, and the labels
    /// of the records that its relationship selects hold as `optionLabels`. A form that saves carries
    /// the record's `version`, which its save sends back (D24).
    pub(crate) async fn show<P: RecordPage>(
        page: &RegisteredRecordPage<P>,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        record: Model<P>,
        version: Option<Value>,
        frame: RecordFrame,
    ) -> laravel::Result<inertia::Page>
    where
        User<P>: PanelUser,
    {
        P::authorize(user, &record).await?.authorize()?;
        let (form, access) = page.form().schema_for(user).await?;
        let data = P::mount(user, &record).await?;
        let submit_denial = match P::HAS_SUBMIT {
            true => denial(P::authorize_submit(user, &record).await?),
            false => None,
        };
        let submit = P::HAS_SUBMIT && submit_denial.is_none();
        let operation = match submit {
            true => Operation::Edit,
            false => Operation::View,
        };
        let schema = schema::Page {
            v: schema::Version,
            slug: frame.slug,
            title: P::heading(user, &record, &data),
            subheading: None,
            form,
            submit,
            submit_label: None,
            submit_denial,
            header_actions: Vec::new(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        };
        let (mut shown, file_urls, entry_urls) = mounted_record(page.form(), operation, data, &access).await?;
        let option_labels = match related_models(page.form()).is_empty() {
            true => None,
            false => Some(form_option_labels(panel, user, page.form(), &shown).await?),
        };
        if let (true, Some(version)) = (submit, version) {
            shown.insert("version".into(), version);
        }
        let mut props = Props::new()
            .with("page", schema)
            .with("record", shown)
            .with("fileUrls", file_urls)
            .with("entryUrls", entry_urls)
            .with("formActions", Map::new())
            .with("isProfile", false)
            .with("headerWidgets", Vec::<Value>::new())
            .with("footerWidgets", Vec::<Value>::new())
            .with("breadcrumbs", frame.breadcrumbs)
            .with("subNavigation", frame.sub_navigation);
        if let Some(labels) = option_labels {
            props.insert("optionLabels", labels);
        }
        if let Some(badges) = frame.sub_navigation_badges {
            props.insert("subNavigationBadges", badges);
        }
        Ok(inertia::render(PageComponent::PagesShow, props).without_ssr())
    }

    /// Submits a record page's form, `PATCH {panel}/{resource}/{key}/{slug}`, on the record of
    /// `resource` whose route key is `key`, under the page's `authorize` and its `authorize_submit`, in
    /// the panel's database transaction when it has one, or when the input carries a version. The
    /// record is read again and locked there, and authorized again, as an earlier save left it. When
    /// the input carries the `version` that the page showed and the record changed since, as another
    /// save on this page or on the record's edit page left it, nothing is written and the page receives
    /// the `conflict` with the form's current values to merge, as an edit page does (D24). Otherwise
    /// the page's `submit` gets the record and the data that the fields' rules validated, and the
    /// files that the form uploaded settle once the transaction has committed or rolled back, then
    /// the page shows its toast and goes where it leads, or back to the page. A page without `submit` is a `404`, and a
    /// Precognition request validates the input and submits nothing (D29).
    pub(crate) async fn update<P: RecordPage>(
        page: &RegisteredRecordPage<P>,
        panel: &AnyPanel<User<P>>,
        user: &User<P>,
        resource: &dyn Resource<User<P>>,
        key: &str,
        mut input: Map<String, Value>,
    ) -> laravel::Result<Response>
    where
        User<P>: PanelUser,
    {
        let record: Model<P> = resource
            .authorization()
            .owner(user, crate::ResourcePage::View(key))
            .await?
            .downcast()?;
        authorize_submit::<P>(user, &record).await?;
        let sent = input.remove("version");
        let path = record_page_path(resource.identity().slug(), key, P::SLUG);
        // The row stays locked from the check to the write, as an edit page's does.
        let transaction = panel.writes.database_transactions || sent.is_some();
        let mut stored = None;
        let submit = async {
            // A save that came first, such as one that changed who may edit the record, is seen here.
            let record: Model<P> = resource.authorization().locked_owner(user, key).await?.downcast()?;
            authorize_submit::<P>(user, &record).await?;
            let data = P::mount(user, &record).await?;
            // Validating isn't saving, so a save since the page opened is no conflict yet.
            if let (Some(sent), Some(current), None) = (
                sent,
                resource
                    .reads()
                    .record_version(&crate::ErasedRecord::new(resource.identity().slug(), &record))?,
                Precognition::current(),
            ) && sent != current
            {
                let access = page.form().schema_for(user).await?.1;
                let (theirs, _, _) = mounted_record(page.form(), Operation::Edit, data, &access).await?;
                return Ok(Submitted::Conflict(schema::Conflict {
                    theirs,
                    version: current,
                }));
            }
            let mounted = object(serde_json::to_value(data)?)?;
            let (data, files) = page.validate(panel, user, &record, &path, input, mounted).await?;
            stored = Some(files);
            P::submit(user, &record, data)
                .await
                .map(|result| Submitted::Saved(Box::new(result)))
        };
        let submitted = crate::page::transaction(transaction, Box::pin(submit)).await;
        settle(stored, has_committed(&submitted)).await?;
        if Precognition::current().is_some() {
            return precognition::respond(submitted);
        }
        match submitted {
            Ok(Submitted::Saved(result)) => {
                let (notification, redirect) = (*result).into_visit(panel)?;
                notification
                    .unwrap_or_else(|| Notification::new(panel.trans("resources.saved", &[])).status(Status::Success))
                    .send()?;
                Ok(Redirect::to(redirect.unwrap_or_else(|| panel.url(&format!("/{path}")))).into_response())
            }
            // A conflict goes back to the page, as an edit page's does, never as a 409.
            Ok(Submitted::Conflict(conflict)) => {
                inertia::flash("conflict", conflict)?;
                Ok(Redirect::back().into_response())
            }
            Err(error) => respond(panel, Err::<(), _>(error), String::new(), |()| Redirect::back()),
        }
    }

    /// Whether `user` may submit the record page `P` on `record`, or search and upload for its form:
    /// its `authorize`, then its `authorize_submit`. A page without `submit` is a `404`.
    pub(crate) async fn authorize_submit<P: RecordPage>(user: &User<P>, record: &Model<P>) -> laravel::Result<()> {
        P::authorize(user, record).await?.authorize()?;
        if !P::HAS_SUBMIT {
            return Err(laravel::abort(404));
        }
        P::authorize_submit(user, record).await?.authorize()
    }

    /// How a record page's save went: its `submit` ran, or another save had changed the record since
    /// the page showed it, and nothing was written.
    enum Submitted {
        Saved(Box<ActionResult>),
        Conflict(schema::Conflict),
    }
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
    fn a_save_settles_its_files_as_its_transaction_ended() {
        assert!(has_committed(&Ok(())));
        // A save that failed, or whose `COMMIT` failed, rolled back: its copies go, and its uploads stay.
        assert!(!has_committed::<()>(&Err(laravel::abort(422))));
        assert!(!has_committed::<()>(&Err(laravel::Error::msg(
            "could not serialize access"
        ))));
    }

    #[test]
    fn a_denial_shows_its_own_message() {
        assert_eq!(denial(Access::allow()), None);
        assert_eq!(
            denial(Access::deny("Only editors change the settings.")).as_deref(),
            Some("Only editors change the settings."),
        );
    }
}
