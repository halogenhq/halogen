// The file that a run of an action made, once the panel keeps it. A plain download streams from a one-time link and is
// kept nowhere. A queued run has no request to answer with a file, a relation manager's run has no route of its own for
// the link, and a file that opens over the page is read and then downloaded, so the panel keeps those, on its files
// disk, for as long as a queued export's.

use laravel::context::{self, Context};
use laravel::http::{Download, IntoResponse, header};
use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::{Deserialize, Serialize};

use super::result::is_downloading;
use crate::export::{file_path, is_expired, owner, place, workplace_owner};
use crate::file_details::file_details;
use crate::form::FileStorage;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, reach};
use crate::resource::ResourceAbility;
use crate::schema::props::FileDetails;
use crate::workplace::Workplace;
use crate::{NotificationAction, PanelUser, ResourcePage};

const KEEPS: &str = "halogen.action.files";

const PURPOSE: &str = "halogen.action.file";

// A longer one isn't an extension.
const EXTENSION_LENGTH: usize = 10;

/// Lets the request's run keep the file of an action that opens it, and with `all` that of any action.
pub(crate) fn keep_files(all: bool) {
    context::add_hidden(KEEPS, all);
}

/// Whether a run here makes its file, rather than leave it to a one-time link.
pub(super) fn makes_file(is_openable: bool) -> bool {
    is_downloading()
        || super::queued::is_running()
        || (Context::current().is_some() && context::get_hidden::<bool>(KEEPS).is_some_and(|all| all || is_openable))
}

/// Where an action ran: a resource's list, one of its records, a relation manager of one, or a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RanAt {
    slug: String,
    record: Option<String>,
    manager: Option<Managed>,
    is_page: bool,
}

impl RanAt {
    pub(crate) fn resource(slug: &str) -> Self {
        Self {
            slug: slug.to_owned(),
            record: None,
            manager: None,
            is_page: false,
        }
    }

    pub(super) fn record(slug: &str, key: &str) -> Self {
        Self {
            record: Some(key.to_owned()),
            ..Self::resource(slug)
        }
    }

    pub(crate) fn manager(slug: &str, manager: Managed) -> Self {
        Self {
            manager: Some(manager),
            ..Self::resource(slug)
        }
    }

    pub(crate) fn page(slug: &str) -> Self {
        Self {
            is_page: true,
            ..Self::resource(slug)
        }
    }

    // Apart from the files of the place's exports, whose own route serves them.
    fn directory(&self) -> String {
        format!("{}/actions", place(&self.slug, self.manager.as_ref()))
    }

    // The user's access to the record that the action ran on alone, where the policy has a `view`, or else to the place.
    // The action itself isn't asked again: a run often leaves its record in a state that the action doesn't take, and so
    // does `update`, which stands for a `view` that the policy lacks.
    async fn authorize<U: PanelUser>(&self, panel: &AnyPanel<U>, user: &U, action: &str) -> laravel::Result<()> {
        if self.is_page {
            let page = panel.pages.iter().find(|page| page.slug() == self.slug);
            let page = page.ok_or_else(|| laravel::abort(404))?;
            return page.authorize(user).await?.authorize();
        }
        let resource = reach(panel, user, &self.slug, self.manager.as_ref(), action).await?;
        if self.manager.is_some() {
            return Ok(());
        }
        let authorization = resource.authorization();
        if let Some(key) = self.record.as_deref().filter(|_| authorization.declares_view()) {
            authorization.owner(user, ResourcePage::View(key)).await?;
        } else if !authorization.can(user, ResourceAbility::ViewAny).await? {
            return Err(laravel::abort(403));
        }
        Ok(())
    }
}

/// A file that a run made, on the panel's files disk. Encrypted, it is the token of the notification's action.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KeptFile {
    purpose: String,
    owner: String,
    ran_at: RanAt,
    action: String,
    file: String,
    name: String,
    is_openable: bool,
}

impl KeptFile {
    pub(super) async fn store<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        (ran_at, action): (RanAt, &str),
        download: Download,
        is_openable: bool,
    ) -> laravel::Result<Self> {
        // `Download` keeps its name and its body to itself, and answers a response with both.
        let response = download.into_response();
        if !response.status().is_success() {
            return Err(laravel::Error::msg(format!(
                "the file of the action `{action}` has a header that isn't valid"
            )));
        }
        let name = response
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .and_then(|value| value.to_str().ok())
            .and_then(name_of)
            .unwrap_or_else(|| action.to_owned());
        let kept = Self {
            purpose: PURPOSE.to_owned(),
            owner: workplace_owner(&owner(user), &Workplace::current()),
            ran_at,
            action: action.to_owned(),
            file: format!("{}.{}", laravel::str::ulid(), extension_of(&name)),
            name,
            is_openable,
        };
        storage(panel)
            .disk()?
            .write_stream(&kept.path(), response.into_http().into_body().into_data_stream())
            .await?;
        Ok(kept)
    }

    fn path(&self) -> String {
        file_path(&self.owner, &self.ran_at.directory(), &self.file)
    }

    /// What the browser opens or downloads, whose links end as those of a record's file do.
    pub(super) async fn details<U: PanelUser>(&self, panel: &AnyPanel<U>) -> laravel::Result<FileDetails> {
        let details = file_details(&storage(panel), &self.path(), Some(&self.name)).await?;
        Ok(if self.is_openable {
            details
        } else {
            FileDetails {
                mime_type: None,
                url: None,
                viewer: None,
                ..details
            }
        })
    }

    /// The action of the notification that a queued run ends with.
    pub(super) fn action<U: PanelUser>(&self, panel: &AnyPanel<U>) -> laravel::Result<NotificationAction> {
        let label = if self.is_openable {
            "actions.queued.open"
        } else {
            "files.viewer.download"
        };
        let token = laravel::crypt::encrypt(self)?;
        let url = panel.url(&format!(
            "/queued-runs/files?file={}",
            utf8_percent_encode(&token, NON_ALPHANUMERIC)
        ));
        Ok(NotificationAction::new(panel.trans(label, &[]))
            .run_url(url)
            .mark_as_read())
    }
}

/// The file of `token` for `user`, whose access to the place where the action ran is checked again. None once the panel
/// keeps it no longer.
pub(crate) async fn kept_file<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    token: &str,
) -> laravel::Result<Option<FileDetails>> {
    let kept = laravel::crypt::decrypt::<KeptFile>(token)
        .ok()
        .filter(|kept| kept.purpose == PURPOSE && kept.owner == workplace_owner(&owner(user), &Workplace::current()))
        .ok_or_else(|| laravel::abort(404))?;
    kept.ran_at.authorize(panel, user, &kept.action).await?;
    if is_expired(&kept.path(), panel.files.exports_retention) {
        return Ok(None);
    }
    let details = kept.details(panel).await?;
    Ok(details.download_url.is_some().then_some(details))
}

fn storage<U: PanelUser>(panel: &AnyPanel<U>) -> FileStorage {
    let mut storage = FileStorage::default();
    if let Some(disk) = &panel.files.disk {
        storage.set_disk(disk.clone());
    }
    storage
}

// The `filename*` of a name that the `filename` can't write, or the `filename`.
fn name_of(disposition: &str) -> Option<String> {
    if let Some((_, encoded)) = disposition.rsplit_once("; filename*=UTF-8''")
        && !encoded.contains('"')
    {
        return Some(percent_decode_str(encoded).decode_utf8().ok()?.into_owned());
    }
    let (_, quoted) = disposition.split_once("filename=\"")?;
    Some(quoted.strip_suffix('"')?.to_owned())
}

fn extension_of(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .filter(|extension| {
            (1..=EXTENSION_LENGTH).contains(&extension.len())
                && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .unwrap_or_else(|| "bin".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_file_has_the_name_of_its_download() {
        for name in [
            "statement.csv",
            "Hoá đơn 12 \"bản cuối\".pdf",
            "50%.txt",
            "a\"; filename*=UTF-8''b.csv",
            "notes",
        ] {
            let response = Download::new(name, "contents").into_response();
            let disposition = response.headers()[header::CONTENT_DISPOSITION].to_str().unwrap();
            assert_eq!(name_of(disposition).as_deref(), Some(name));
        }
    }

    #[test]
    fn a_kept_files_path_has_a_plain_extension() {
        for (name, extension) in [
            ("statement.CSV", "csv"),
            ("archive.tar.gz", "gz"),
            ("notes", "bin"),
            ("dot.", "bin"),
            ("a.b/../../c", "bin"),
            ("a.extensionlong", "bin"),
        ] {
            assert_eq!(extension_of(name), extension, "{name}");
        }
    }

    #[test]
    fn a_manager_and_a_page_keep_their_files_apart_from_the_resources_exports() {
        let posts = RanAt::resource("posts").directory();
        let comments = RanAt::manager("posts", Managed::new("7", "comments")).directory();
        assert_eq!(posts, "posts/actions");
        assert_ne!(posts, comments);
        assert!(comments.ends_with("/actions"));
    }
}
