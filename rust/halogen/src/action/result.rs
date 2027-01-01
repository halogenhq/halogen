use laravel::http::Download;
use serde_json::{Map, Value};

use super::files::{KeptFile, RanAt};
use super::{ActionName, RevealedValues};
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::schema::props::FileDetails;
use crate::{Notification, NotificationAction, Panel, PanelId, PanelUser, schema};

/// What a run of an action leads to: the toast it shows, and the page it goes to, or the file it
/// downloads. Without a [`redirect`](Self::redirect), the user stays on the page the action ran from.
///
/// ```ignore
/// Ok(ActionResult::success("Comment approved."))
/// Ok(ActionResult::success(Notification::new("Published.").body(post.title.clone()).persistent())
///     .redirect(PostResource::url(ResourcePage::View(&post.id))?))
/// Ok(ActionResult::danger("The newsletter service refused the issue."))
/// Ok(ActionResult::none().redirect_external(format!("https://pay.example.com/invoices/{}", invoice.id)).open_in_new_tab())
/// Ok(ActionResult::download(Download::stream("statement.csv", rows)))
/// Ok(ActionResult::reveal(RevealedValues::new("API key rotated").value("API key", key)))
/// Ok(ActionResult::partial(["Emailed the readers"], [ActionStep::new("Posted to the partner feed").reason("The feed is down")]))
/// Ok(ActionResult::success("Published.").data(Published { at: post.published_at }))
/// ```
///
/// The toast, the redirect and the download are the run's presentation, which the panel shows.
/// [`data`](Self::data) carries the action's application data beside them, for the interfaces
/// that read a run's outcome rather than its words.
///
/// A redirect elsewhere than a visit goes only to a URL that is relative, or whose scheme is `http`,
/// `https`, `mailto` or `tel`: any other, such as `javascript:`, fails the run with a `500`, and the
/// page stays.
#[derive(Debug)]
pub struct ActionResult {
    pub(crate) notification: Option<Notification>,
    pub(super) redirect: Option<Redirect>,
    download: Option<Download>,
    is_openable: bool,
    // The download, once the panel keeps it, for the page that the run goes back to.
    file: Option<FileDetails>,
    pending_download: Option<Map<String, Value>>,
    pending_queue: Option<PendingQueue>,
    partial: Option<Partial>,
    revealed: Option<RevealedValues>,
    data: Option<Result<Value, String>>,
    undo: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Partial {
    completed: Vec<ActionStep>,
    incomplete: Vec<ActionStep>,
}

/// A step of an action's run, which [`ActionResult::partial`] reports as finished or not: a label,
/// and why it didn't finish, when it says.
///
/// ```ignore
/// ActionStep::new("Posted to the partner feed").reason("The feed is down")
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionStep {
    label: String,
    reason: Option<String>,
}

impl ActionStep {
    /// The step labelled `label`, such as "Emailed the readers".
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into().text(),
            reason: None,
        }
    }

    /// Why the step didn't finish, which the toast shows beside its label.
    pub fn reason(mut self, reason: impl Into<Label>) -> Self {
        self.reason = Some(reason.into().text());
        self
    }

    fn text(&self, panel: &dyn Translate) -> String {
        match &self.reason {
            Some(reason) => panel.trans(
                "actions.partial.step_because",
                &[("label", &self.label), ("reason", reason)],
            ),
            None => self.label.clone(),
        }
    }
}

impl From<&str> for ActionStep {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for ActionStep {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// What an action's definition lets its run answer with.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Answers {
    pub(super) downloads: bool,
    pub(super) openable: bool,
    pub(super) reveals: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Redirect {
    Visit(String),
    External(String),
    NewTab(String),
}

impl ActionResult {
    /// Shows `notification` as a success toast: a title, as in `success("Published.")`, or a
    /// [`Notification`] with a body, actions or a duration, whose status this sets.
    pub fn success(notification: impl Into<Notification>) -> Self {
        Self::notify(notification.into().status(schema::Status::Success))
    }

    /// Shows `notification` as a danger toast, as [`success`](Self::success) shows a success one,
    /// for a run that did nothing the user asked for, such as a refused delivery.
    pub fn danger(notification: impl Into<Notification>) -> Self {
        Self::notify(notification.into().status(schema::Status::Danger))
    }

    /// Shows no toast of its own. A page's `submit` then shows the panel's "Saved".
    pub fn none() -> Self {
        Self {
            notification: None,
            redirect: None,
            download: None,
            is_openable: false,
            file: None,
            pending_download: None,
            pending_queue: None,
            partial: None,
            revealed: None,
            data: None,
            undo: None,
        }
    }

    /// Reports a run that did part of its work: the steps in `completed` finished and those in
    /// `incomplete` didn't, for an action that does useful work before a later step fails, such as an
    /// issue emailed to its readers whose post to a partner's feed failed. The panel shows it as a
    /// warning toast titled "Done in part" that lists both, never as a success.
    pub fn partial(
        completed: impl IntoIterator<Item = impl Into<ActionStep>>,
        incomplete: impl IntoIterator<Item = impl Into<ActionStep>>,
    ) -> Self {
        Self {
            partial: Some(Partial {
                completed: completed.into_iter().map(Into::into).collect(),
                incomplete: incomplete.into_iter().map(Into::into).collect(),
            }),
            ..Self::none()
        }
    }

    /// Whether the run did part of its work (see [`partial`](Self::partial)).
    pub fn is_partial(&self) -> bool {
        self.partial.is_some()
    }

    /// Carries `value`, the action's application data, such as the time a post was published, beside
    /// the run's presentation. The panel's toast, redirect and download don't show it; the
    /// interfaces that read a run's outcome rather than its words return it. A value that doesn't
    /// serialize fails the run with a `500`.
    pub fn data(mut self, value: impl serde::Serialize) -> Self {
        self.data = Some(serde_json::to_value(value).map_err(|error| error.to_string()));
        self
    }

    /// The action's application data, as JSON, which [`data`](Self::data) carries.
    ///
    /// # Errors
    ///
    /// When the value didn't serialize.
    pub fn data_value(&self) -> laravel::Result<Option<&Value>> {
        match &self.data {
            None => Ok(None),
            Some(Ok(value)) => Ok(Some(value)),
            Some(Err(error)) => Err(laravel::Error::msg(format!(
                "the action's data doesn't serialize: {error}"
            ))),
        }
    }

    /// Shows `notification` with the status it has, such as an `Info` toast that tells what the run
    /// found.
    pub fn notify(notification: Notification) -> Self {
        Self {
            notification: Some(notification),
            ..Self::none()
        }
    }

    /// Answers with `download`, a file that the browser saves while the page stays, such as a
    /// statement that `laravel::http::Download::stream` writes as it sends it. Only an action whose
    /// definition [`downloads`](super::ActionDefinition::downloads), or is
    /// [`openable`](super::ActionDefinition::openable), may answer with one: the panel fails the run of
    /// any other with a `500`. A download shows no toast. A run that finds nothing to put in its file
    /// answers with a toast instead.
    pub fn download(download: Download) -> Self {
        Self {
            download: Some(download),
            ..Self::none()
        }
    }

    /// Shows `values` once, such as a key that the run just made, in a dialog over the page that the run
    /// leads to, with a button that copies each. Only an action whose definition
    /// [`reveals`](super::ActionDefinition::reveals) may answer with them: the panel fails the run of any
    /// other with a `500`, and one that leads outside the panel, where nothing shows them.
    ///
    /// The page's answer alone has the values. They go in no toast, notification, activity log or event,
    /// and a program can't run the action, which would lose them.
    pub fn reveal(values: RevealedValues) -> Self {
        Self {
            revealed: Some(values),
            ..Self::none()
        }
    }

    pub(crate) fn has_revealed(&self) -> bool {
        self.revealed.is_some()
    }

    pub(crate) fn or_notify(mut self, notification: impl FnOnce() -> Notification) -> Self {
        self.notification.get_or_insert_with(notification);
        self
    }

    pub(crate) fn has_file(&self) -> bool {
        self.file.is_some()
    }

    pub(crate) fn with_toast_action(mut self, action: NotificationAction, panel: &dyn Translate) -> Self {
        let toast = self
            .notification
            .take()
            .unwrap_or_else(|| Notification::new(panel.trans("actions.done", &[])).status(schema::Status::Success));
        self.notification = Some(toast.action(action));
        self
    }

    // It stays until the user closes it, which gives the time to undo.
    pub(crate) fn with_undo_action(self, action: NotificationAction, panel: &dyn Translate) -> Self {
        let mut result = self.with_toast_action(action, panel);
        result.notification = result.notification.map(Notification::persistent);
        result
    }

    /// Offers to undo the run with the record action `A` of the same resource, on the record that the
    /// run ran on: the run's toast stays until the user closes it, with `A` under it, for a user whom
    /// `A` lets run on the record as the run left it. `A` collects no input, and is one of the
    /// resource's record actions, or of its edit and View pages' headers; the panel fails the run
    /// with a `500` otherwise. The built-in [`DeleteAction`] offers [`RestoreAction`] so on a resource
    /// that soft-deletes its records.
    ///
    /// ```ignore
    /// async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
    ///     post.update().archived_at(laravel::now()).await?;
    ///     Ok(ActionResult::success("Archived.").undo::<Unarchive>())
    /// }
    /// ```
    ///
    /// The toast offers `A` like any other record action, so `A` authorizes and runs on its own. It takes
    /// the place of the undo of an [`undoable`](super::ActionDefinition::undoable) action, which puts back
    /// what a run changed on several records too.
    ///
    /// [`DeleteAction`]: super::DeleteAction
    /// [`RestoreAction`]: super::RestoreAction
    pub fn undo<A: ActionName>(mut self) -> Self {
        self.undo = Some(A::NAME);
        self
    }

    pub(crate) fn take_undo(&mut self) -> Option<&'static str> {
        self.undo.take()
    }

    /// Goes to `url` after the run, with an Inertia visit, such as
    /// `PostResource::url(ResourcePage::Edit(&post.id))?`.
    pub fn redirect(mut self, url: impl Into<String>) -> Self {
        self.redirect = Some(Redirect::Visit(url.into()));
        self
    }

    // Where a run goes back to when its request names no page, as a program's or a test's names none.
    pub(crate) fn back_to(mut self, page: Option<String>) -> Self {
        if self.redirect.is_none() {
            self.redirect = page.map(Redirect::Visit);
        }
        self
    }

    /// Goes to `url` after the run with a full page load, through `inertia::location`, as another
    /// site's page needs, such as a payment provider's.
    pub fn redirect_external(mut self, url: impl Into<String>) -> Self {
        self.redirect = Some(Redirect::External(url.into()));
        self
    }

    /// Opens the redirect's URL in a new tab instead, while the page the action ran from stays and
    /// shows the run's toast.
    pub fn open_in_new_tab(mut self) -> Self {
        if let Some(Redirect::Visit(url) | Redirect::External(url)) = self.redirect.take() {
            self.redirect = Some(Redirect::NewTab(url));
        }
        self
    }

    pub(crate) fn pending_download(input: Map<String, Value>) -> Self {
        Self {
            pending_download: Some(input),
            ..Self::none()
        }
    }

    /// Whether the run is a download action's first request, which checked it and leaves the action
    /// to the download's link.
    pub fn is_pending_download(&self) -> bool {
        self.pending_download.is_some()
    }

    pub(crate) fn take_pending_download(&mut self) -> Option<Map<String, Value>> {
        self.pending_download.take()
    }

    pub(super) fn pending_queue(pending: PendingQueue) -> Self {
        Self {
            pending_queue: Some(pending),
            ..Self::none()
        }
    }

    /// Whether the run is a queued action's request, which checked it and leaves the action to its
    /// job.
    pub fn is_pending_queue(&self) -> bool {
        self.pending_queue.is_some()
    }

    pub(crate) fn take_pending_queue(&mut self) -> Option<PendingQueue> {
        self.pending_queue.take()
    }

    pub(crate) fn take_download(&mut self) -> Option<Download> {
        self.download.take()
    }

    // The answer of an action whose definition is `answers`.
    pub(super) fn declared(mut self, answers: Answers) -> laravel::Result<Self> {
        if self.download.is_some() && !answers.downloads {
            return Err(undeclared_download());
        }
        if self.revealed.is_some() && !answers.reveals {
            return Err(laravel::Error::msg(
                "the action answered with values to reveal: declare `reveals()` in its definition",
            ));
        }
        self.is_openable = answers.openable;
        Ok(self)
    }

    // Keeps the run's file, if it made one.
    pub(super) async fn keep<U: PanelUser>(
        &mut self,
        panel: &AnyPanel<U>,
        user: &U,
        ran_at: (RanAt, &str),
    ) -> laravel::Result<Option<KeptFile>> {
        let is_openable = self.is_openable;
        match self.take_download() {
            Some(download) => Ok(Some(KeptFile::store(panel, user, ran_at, download, is_openable).await?)),
            None => Ok(None),
        }
    }

    // As `keep`, for the page that the run goes back to, which opens the file or downloads it.
    pub(crate) async fn with_file<U: PanelUser>(
        mut self,
        panel: &AnyPanel<U>,
        user: &U,
        ran_at: (RanAt, &str),
    ) -> laravel::Result<Self> {
        if let Some(file) = self.keep(panel, user, ran_at).await? {
            self.file = Some(file.details(panel).await?);
        }
        Ok(self)
    }

    // What a download's link answers: the file, or the page it came from, with the toast that says why there is none.
    pub(crate) fn respond_file(mut self, panel: &dyn Translate) -> laravel::Result<laravel::http::Response> {
        use laravel::http::IntoResponse;

        if let Some(download) = self.take_download() {
            return Ok(download.into_response());
        }
        if self.notification.is_none() && self.partial.is_none() {
            return Err(laravel::Error::msg(
                "a download action answered without a file: return `ActionResult::download`, or a toast that says why",
            ));
        }
        self.respond(panel, None)
    }

    pub(crate) fn into_visit(self, panel: &dyn Translate) -> laravel::Result<(Option<Notification>, Option<String>)> {
        self.data_value()?;
        let notification = self.toast(panel);
        match (self.redirect, self.download.is_some() || self.revealed.is_some()) {
            (None, false) => Ok((notification, None)),
            (Some(Redirect::Visit(url)), false) => Ok((notification, Some(url))),
            _ => Err(laravel::Error::msg(
                "this action can only visit a page: a full page load, a new tab, a download or values to reveal need a \
                 page's action",
            )),
        }
    }

    pub(crate) fn respond(
        self,
        panel: &dyn Translate,
        referer: Option<&str>,
    ) -> laravel::Result<laravel::http::Response> {
        use laravel::http::{IntoResponse, Redirect as To};

        if self.download.is_some() {
            return Err(undeclared_download());
        }
        self.data_value()?;
        let notification = self.toast(panel);
        let redirect = match self.redirect {
            Some(Redirect::External(url)) => Some(Redirect::External(allowed_url(url)?)),
            Some(Redirect::NewTab(url)) => Some(Redirect::NewTab(allowed_url(url)?)),
            redirect => redirect,
        };
        let revealed = self.revealed.as_ref().map(RevealedValues::to_schema).transpose()?;
        if let Some(revealed) = revealed {
            if matches!(redirect, Some(Redirect::External(_))) {
                return Err(laravel::Error::msg(
                    "an action can't reveal values and leave the panel, whose page shows them: open the address in a \
                     new tab with `open_in_new_tab`",
                ));
            }
            laravel::inertia::flash("revealedValues", revealed)?;
        }
        if let Some(notification) = notification {
            notification.send()?;
        }
        if let Some(file) = self.file {
            laravel::inertia::flash("file", file)?;
        }
        Ok(match redirect {
            None => To::back().into_response(),
            Some(Redirect::Visit(to)) => To::to(keep_list_query(to, referer)).into_response(),
            Some(Redirect::External(url)) => laravel::inertia::location(url)?.into_response(),
            Some(Redirect::NewTab(url)) => {
                laravel::inertia::flash("openUrl", url)?;
                To::back().into_response()
            }
        })
    }
}

impl ActionResult {
    pub(super) fn toast(&self, panel: &dyn Translate) -> Option<Notification> {
        let Some(partial) = &self.partial else {
            return self.notification.clone();
        };
        let list = |steps: &[ActionStep]| steps.iter().map(|step| step.text(panel)).collect::<Vec<_>>().join(", ");
        let mut lines = Vec::new();
        if let Some(body) = self
            .notification
            .clone()
            .and_then(|toast| schema::Notification::from(toast).body)
        {
            lines.push(body);
        }
        if !partial.completed.is_empty() {
            lines.push(panel.trans("actions.partial.completed", &[("steps", &list(&partial.completed))]));
        }
        if !partial.incomplete.is_empty() {
            lines.push(panel.trans("actions.partial.incomplete", &[("steps", &list(&partial.incomplete))]));
        }
        let notification = match &self.notification {
            Some(notification) => notification.clone(),
            None => Notification::new(panel.trans("actions.partial.title", &[])),
        };
        Some(notification.body(lines.join(" ")).status(schema::Status::Warning))
    }
}

pub(crate) trait Translate {
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String;
}

impl<U: PanelUser> Translate for AnyPanel<U> {
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
        AnyPanel::trans(self, key, replacements)
    }
}

impl<U: PanelUser, I: PanelId> Translate for Panel<U, I> {
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
        AnyPanel::trans(self, key, replacements)
    }
}

fn undeclared_download() -> laravel::Error {
    laravel::Error::msg("the action answered with a download: declare `downloads()` in its definition")
}

fn allowed_url(url: String) -> laravel::Result<String> {
    if crate::url::is_safe_url(&url) {
        Ok(url)
    } else {
        Err(laravel::Error::msg(format!(
            "an action can't lead to `{url}`: only to a relative URL, or one whose scheme is http, https, mailto or tel"
        )))
    }
}

// The redirect keeps `to`'s own path, so a forged `Referer` can't lead elsewhere.
fn keep_list_query(to: String, referer: Option<&str>) -> String {
    let Some((path, query)) = referer.and_then(|referer| path_and_query(referer).split_once('?')) else {
        return to;
    };
    if path != path_and_query(&to) {
        return to;
    }
    let query = query
        .split('&')
        .filter(|pair| {
            !matches!(
                pair.split_once('=').map_or(*pair, |(name, _)| name),
                "" | "create" | "edit"
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    if query.is_empty() { to } else { format!("{to}?{query}") }
}

fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("", |start| &rest[start..]),
        None => url,
    }
}

const DOWNLOADING: &str = "halogen.download";

pub(crate) fn start_download() {
    laravel::context::add_hidden(DOWNLOADING, true);
}

pub(crate) fn is_downloading() -> bool {
    laravel::context::Context::current().is_some() && laravel::context::get_hidden::<bool>(DOWNLOADING) == Some(true)
}

/// A queued action's run that its request checked, which its job runs with.
#[derive(Debug, Clone, Default)]
pub(crate) struct PendingQueue {
    pub(crate) input: Map<String, Value>,
    pub(crate) label: String,
    pub(crate) options: super::queued::RunOptions,
}

#[cfg(test)]
mod tests {
    use serde::Serialize;
    use serde_json::json;

    use super::*;

    struct Keys;

    impl Translate for Keys {
        fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
            let message = match key {
                "actions.partial.title" => "Partly done",
                "actions.partial.completed" => "Done: :steps.",
                "actions.partial.incomplete" => "Not done: :steps.",
                "actions.partial.step_because" => ":label (:reason)",
                other => other,
            };
            crate::i18n::replace(message, replacements)
        }
    }

    #[test]
    fn a_partial_run_shows_a_warning_that_lists_what_it_did_and_did_not() {
        let partial = ActionResult::partial(
            ["Emailed the readers"],
            [ActionStep::new("Posted to the partner feed").reason("the feed is down")],
        );
        assert!(partial.is_partial());
        assert_eq!(
            partial.toast(&Keys),
            Some(
                Notification::new("Partly done")
                    .body("Done: Emailed the readers. Not done: Posted to the partner feed (the feed is down).")
                    .status(schema::Status::Warning)
            )
        );

        let titled = ActionResult::partial(Vec::<ActionStep>::new(), ["Archived the drafts"])
            .or_notify(|| Notification::new("Issue sent").body("To 12 readers."));
        assert_eq!(
            titled.toast(&Keys),
            Some(
                Notification::new("Issue sent")
                    .body("To 12 readers. Not done: Archived the drafts.")
                    .status(schema::Status::Warning)
            )
        );
        assert_eq!(
            ActionResult::success("Published.").toast(&Keys),
            Some(Notification::new("Published.").status(schema::Status::Success))
        );
    }

    #[test]
    fn a_result_carries_its_data_beside_its_toast() {
        #[derive(Serialize)]
        struct Published {
            at: &'static str,
        }
        let result = ActionResult::success("Published.").data(Published { at: "2026-12-06" });
        assert_eq!(result.data_value().unwrap(), Some(&json!({ "at": "2026-12-06" })));
        assert_eq!(ActionResult::none().data_value().unwrap(), None);

        struct Broken;
        impl Serialize for Broken {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("no"))
            }
        }
        let broken = ActionResult::success("Published.").data(Broken);
        assert!(broken.data_value().is_err());
        assert!(
            broken.respond(&Keys, None).is_err(),
            "a run whose data doesn't serialize fails"
        );
    }

    #[test]
    fn a_result_shows_its_toast_with_the_status_its_constructor_names() {
        let success = ActionResult::success("Published.");
        assert_eq!(
            success.notification,
            Some(Notification::new("Published.").status(schema::Status::Success))
        );
        assert_eq!(success.redirect, None);

        let persistent = Notification::new("Refused.").body("The service is down.").persistent();
        let danger = ActionResult::danger(persistent.clone()).redirect("/admin/issues");
        assert_eq!(danger.notification, Some(persistent.status(schema::Status::Danger)));
        assert_eq!(danger.redirect, Some(Redirect::Visit("/admin/issues".into())));

        let info = Notification::new("No redirect.");
        assert_eq!(ActionResult::notify(info.clone()).notification, Some(info));
        let none = ActionResult::none();
        assert!(none.notification.is_none() && none.redirect.is_none() && none.download.is_none());
    }

    #[test]
    fn a_redirect_goes_elsewhere_or_opens_a_new_tab() {
        let external = ActionResult::none().redirect_external("https://pay.example.com/invoices/1");
        assert_eq!(
            external.redirect,
            Some(Redirect::External("https://pay.example.com/invoices/1".into()))
        );
        let tab = ActionResult::none().redirect("/admin/posts/1").open_in_new_tab();
        assert_eq!(tab.redirect, Some(Redirect::NewTab("/admin/posts/1".into())));
        assert_eq!(ActionResult::none().open_in_new_tab().redirect, None);
    }

    #[test]
    fn a_redirect_to_a_script_url_is_refused() {
        for url in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "data:text/html,<script>",
            "vbscript:x",
        ] {
            let error = ActionResult::none()
                .redirect_external(url)
                .respond(&Keys, None)
                .expect_err(url);
            assert_eq!(
                error.status(),
                laravel::http::StatusCode::INTERNAL_SERVER_ERROR,
                "{url}"
            );
            assert!(
                ActionResult::none()
                    .redirect(url)
                    .open_in_new_tab()
                    .respond(&Keys, None)
                    .is_err(),
                "{url}"
            );
        }
        for url in ["https://pay.example.com/1", "/admin/posts", "mailto:editor@example.com"] {
            assert_eq!(allowed_url(url.to_owned()).unwrap(), url);
        }
    }

    #[test]
    fn a_download_streams_its_file_as_an_attachment() {
        use laravel::http::IntoResponse;

        let rows = laravel::stream::iter(["date,fee\n", "2026-11-01,120\n"]);
        let mut result = ActionResult::download(Download::stream("statement.csv", rows));
        let response = result.take_download().expect("a download").into_response();
        let disposition = response.headers()["content-disposition"].to_str().unwrap();
        assert!(
            disposition.starts_with("attachment") && disposition.contains("statement.csv"),
            "{disposition}"
        );
        assert_eq!(response.headers()["content-type"], "text/csv");

        let download = ActionResult::download(Download::new("statement.csv", "date,fee\n"));
        assert!(
            download.respond(&Keys, None).is_err(),
            "only a download action's link answers with a file"
        );
        let visit = ActionResult::download(Download::new("statement.csv", "date,fee\n")).into_visit(&Keys);
        assert!(visit.is_err());
    }

    #[test]
    fn only_an_action_that_reveals_answers_with_values_and_on_a_page_of_the_panel() {
        let revealed = || ActionResult::reveal(RevealedValues::new("Key rotated").value("Key", "key_live_1"));
        let reveals = Answers {
            reveals: true,
            ..Answers::default()
        };
        assert!(revealed().declared(reveals).is_ok());
        for refused in [
            revealed().declared(Answers::default()).map(drop),
            revealed()
                .redirect_external("https://pay.example.com")
                .respond(&Keys, None)
                .map(drop),
            revealed().into_visit(&Keys).map(drop),
        ] {
            let message = refused.expect_err("a refusal").to_string();
            assert!(!message.contains("key_live_1"), "{message}");
        }
        assert_eq!(revealed().toast(&Keys), None);
    }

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
        assert_eq!(
            kept("http://localhost/admin/posts?search=a&edit=12"),
            format!("{}?search=a", list())
        );
        for referer in [
            "http://localhost/admin/posts?create=1",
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
