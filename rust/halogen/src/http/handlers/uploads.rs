use laravel::cache;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rules, ValidatesRequest};

use super::relation_pages::find_record_page;
use crate::export::{owner, owner_key};
use crate::form::{FileRules, Operation, UploadTarget, keep_upload, pending_upload_bytes, upload_rules};
use crate::hash::cache_key;
use crate::page::{parse_record_page_path, record_page_path};
use crate::panel::AnyPanel;
use crate::schema::UploadToken;
use crate::{Panel, collaboration};
use crate::{PanelId, PanelUser};

// `StoreUpload::rules` reads them there, as it doesn't know the panel's user type.
const FILE_RULES: &str = "halogen.upload.rules";

const UPLOAD_LIMIT: Limit = Limit::per_minute(60);

const QUOTA_LOCK_SECONDS: i64 = 30;

#[laravel::input]
pub(crate) struct UploadFor {
    resource: Option<String>,
    page: Option<String>,
    action: Option<String>,
    field: String,
    record: Option<String>,
}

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

// Each target asks what its save or its run would, such as the policy's `create` or `update`. The token binds to the
// target, the field's path and the session, so that no other form and no other user's save takes it.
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
                    let access = resource.schema().form_access(&user).await?;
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
    let turn = cache_key("halogen.uploads.quota", &[&owner_key(&owner)]);
    let token = cache::lock(&turn, QUOTA_LOCK_SECONDS.seconds())?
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
