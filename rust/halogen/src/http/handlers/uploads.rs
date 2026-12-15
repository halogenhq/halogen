use laravel::cache;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rules, ValidatesRequest};

use super::relation_pages::find_record_page;
use crate::PanelId;
use crate::export::owner;
use crate::form::{FileRules, Operation, UploadTarget, keep_upload, pending_upload_bytes, upload_rules};
use crate::http::PanelUser;
use crate::page::{parse_record_page_path, record_page_path};
use crate::panel::AnyPanel;
use crate::schema::UploadToken;
use crate::{Panel, collaboration};

/// The context key of the rules that the upload's field checks it with, which `StoreUpload::rules`
/// reads, as it doesn't know the panel's user type.
const FILE_RULES: &str = "halogen.upload.rules";

/// Uploads one user sends a minute, as Livewire throttles its temporary uploads.
const UPLOAD_LIMIT: Limit = Limit::per_minute(60);

/// How long one of a user's uploads holds their quota's lock at most, and how long the next waits.
const QUOTA_LOCK_SECONDS: i64 = 30;

/// What an upload is for: the file field at `field`, such as `cover`, a repeater item's
/// `speakers.headshot` or a builder block's `sections.sponsor.logo`, of a resource's form, of a schema
/// page's or a record page's form, or of the modal of one of their actions.
#[laravel::input]
pub(crate) struct UploadFor {
    /// The resource's slug, for a resource's form or one of its actions.
    resource: Option<String>,
    /// The page's path under the panel, as its schema's slug gives it: a schema page's, for its form
    /// or one of its header actions, or a record page's on one record, as `posts/12/seo-preview`, for
    /// its form.
    page: Option<String>,
    /// The action's name, such as `upload-slides` or a footer's `publish.schedule-post`, for its modal.
    action: Option<String>,
    field: String,
    /// The route key of the record that the edit page edits or that the action runs on. None on the
    /// create page and for an action that runs on no record.
    record: Option<String>,
}

/// The uploaded file, which the field's rules validate.
#[laravel::input]
pub(crate) struct StoreUpload {
    #[validate(required, file)]
    file: UploadedFile,
}

impl ValidatesRequest for StoreUpload {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        // The route authenticates the user, and `store` checks that they may write the field.
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let file: FileRules = laravel::context::get_hidden(FILE_RULES).unwrap_or_default();
        let rules = rules.field("file", file.rules());
        // The messages name the field by its label, as the save's do, rather than by the request's `file`.
        Ok(match file.label() {
            Some(label) => rules.label("file", label),
            None => rules,
        })
    }
}

/// What an upload for the file field at `field` of the record page at `path`, as
/// `posts/12/seo-preview`, is for, with the field's rules: the page of the record of the resource at
/// that slug, or of a nested resource bound to its parent record, as
/// `meetups/12/agenda-items/3/preview`, which the record's sub-navigation lists, on a record of the
/// user's query scope that the policy lets them view. Any other path is a `404`.
async fn record_page_upload<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    path: &str,
    field: &str,
) -> laravel::Result<(UploadTarget, FileRules)> {
    let (slug, key, page) = parse_record_page_path(path).ok_or_else(|| laravel::abort(404))?;
    let resource = panel.resource_at(user, slug).await?;
    let record_page = find_record_page(&*resource, page)?;
    let owner = resource
        .authorization()
        .owner(user, crate::ResourcePage::View(&key))
        .await?;
    let rules = record_page.upload_rules(user, &owner, field).await?;
    let target = UploadTarget::RecordPage(record_page_path(slug, &key, page));
    Ok((target, rules))
}

/// Uploads a file for a file field: `POST {panel}/uploads`, a multipart form of what the upload is
/// for (see [`UploadFor`]) and `file`, answers `{ "token" }` (see
/// [`FileUpload`](crate::form::FileUpload)). The field's rules validate the file, which waits on the
/// panel's files disk until the save or the run that takes it, in this session.
///
/// - **A resource's form**, with `resource` and `field`: the upload is for a create, which the policy's
///   `create` must allow, or with `record`, for an update of that record, which must be in the user's
///   query scope (a `404` otherwise) and which the policy's `update` must allow.
/// - **A resource's action**, with `action` too: the action must be one that the record of `record`
///   offers the user, or without `record`, one that runs on no record and that the user may run, as
///   for its run.
/// - **A schema page**, with `page` and `field`, and with `action`, one of its header actions: the
///   page's policy, and the action's `authorize`, must allow the user.
/// - **A record page**, with `page`, its path on the record, and `field`: the record must be in the
///   user's query scope and one that the policy lets them view (a `404` otherwise), and the page's
///   `authorize` and `authorize_submit` must allow them. The token binds to that record's page.
///
/// The user must also be allowed to change the field: a field hidden from them, or one they may not
/// change, is a `403`. Any other field is a `404`. The token binds to what the upload is for and to
/// the field's path, so that no other form or modal takes it, and to the session, so that no other
/// user's save takes it. An image attached in a
/// [`collaborative`](crate::form::RichEditor::collaborative) editor's document is the exception: the
/// user must be one who may join the document, as its sync route asks, and the token binds to the
/// record instead, so that the save of any participant takes it. Each user uploads at most 60 files a
/// minute, and with [`Panel::max_pending_upload_bytes`], holds at most that many bytes in uploads
/// that no save has taken yet: the user's uploads then count and store their files one at a time,
/// through a lock of the application's cache.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Json<UploadToken>> {
    let owner = owner(&user);
    rate_limit::attempt(&format!("halogen.uploads:{owner}"), UPLOAD_LIMIT).await??;
    request.load_input().await?;
    let upload: UploadFor = request.parse()?;
    let mut document = None;
    let (target, rules) = match (&upload.resource, &upload.page) {
        (Some(slug), None) => {
            let resource = panel.resource_at(&user, slug).await?;
            let rules = match &upload.action {
                Some(action) => {
                    let key = upload.record.as_deref();
                    resource
                        .actions()
                        .action_upload(&user, key, action, &upload.field)
                        .await?
                }
                None => {
                    let fields = resource.schema().form_fields();
                    let operation = match &upload.record {
                        Some(key) => {
                            resource
                                .authorization()
                                .owner(&user, crate::ResourcePage::Edit(key))
                                .await?;
                            let shared = fields.iter().any(|field| {
                                field.name() == upload.field && collaboration::sync::is_collaborative(field)
                            });
                            if shared && panel.features.collaboration_drafts.is_some() {
                                let (_, _, key) =
                                    collaboration::sync::join(&panel, &user, slug, key, &upload.field).await?;
                                document = Some(key);
                            }
                            Operation::Edit
                        }
                        None if resource.authorization().can_create(&user).await? => Operation::Create,
                        None => return Err(laravel::abort(403)),
                    };
                    let (_, access) = resource.schema().form_for(&user).await?;
                    upload_rules(&fields, &access, &upload.field, operation)?
                }
            };
            let target = match upload.action {
                Some(action) => UploadTarget::ResourceAction(slug.clone(), action),
                None => UploadTarget::Resource(slug.clone()),
            };
            (target, rules)
        }
        (None, Some(slug)) => match panel.pages.iter().find(|page| page.slug() == slug) {
            Some(page) => {
                let rules = page
                    .upload_rules(&user, upload.action.as_deref(), &upload.field)
                    .await?;
                let target = match upload.action {
                    Some(action) => UploadTarget::PageAction(slug.clone(), action),
                    None => UploadTarget::Page(slug.clone()),
                };
                (target, rules)
            }
            None if upload.action.is_none() => record_page_upload(&panel, &user, slug, &upload.field).await?,
            None => return Err(laravel::abort(404)),
        },
        _ => return Err(laravel::abort(404)),
    };
    laravel::context::add_hidden(FILE_RULES, rules);
    let file: StoreUpload = request.validate().await?;
    let files = panel.files.disk.as_deref();
    let keep = async || keep_upload(files, &owner, &target, &upload.field, &file.file, document.clone()).await;
    let Some(max) = panel.files.max_pending_upload_bytes else {
        return Ok(Json(UploadToken { token: keep().await? }));
    };
    // The user's uploads take turns between the count and the write, so that several at once can't
    // each count the same pending bytes and together pass the quota.
    let token = cache::lock(&format!("halogen.uploads.quota:{owner}"), QUOTA_LOCK_SECONDS.seconds())?
        .block(QUOTA_LOCK_SECONDS.seconds())
        .get(async || {
            if pending_upload_bytes(files, &owner).await? + file.file.size() > max {
                let message = panel.trans("uploads.quota", &[]);
                return Err(InvalidInput::new().with("file", message).into());
            }
            keep().await
        })
        .await?;
    Ok(Json(UploadToken { token }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{UploadRequest, UploadTarget as Target};

    fn sent(request: UploadRequest) -> UploadFor {
        serde_json::from_value(serde_json::to_value(request).unwrap()).unwrap()
    }

    #[test]
    fn an_upload_reads_the_contracts_request() {
        let upload = sent(UploadRequest {
            target: Target::Resource {
                resource: "posts".into(),
                record: Some("12".into()),
                action: Some("publish.schedule-post".into()),
            },
            field: "cover".into(),
        });
        assert_eq!(
            (
                upload.resource.as_deref(),
                upload.page.as_deref(),
                upload.record.as_deref()
            ),
            (Some("posts"), None, Some("12"))
        );
        assert_eq!(
            (upload.action.as_deref(), upload.field.as_str()),
            (Some("publish.schedule-post"), "cover")
        );
        let upload = sent(UploadRequest {
            target: Target::Page {
                page: "settings".into(),
                action: None,
            },
            field: "logo".into(),
        });
        assert_eq!(
            (
                upload.resource.as_deref(),
                upload.page.as_deref(),
                upload.action.as_deref()
            ),
            (None, Some("settings"), None)
        );
    }
}
