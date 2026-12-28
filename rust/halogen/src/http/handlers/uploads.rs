use std::borrow::Cow;
use std::marker::PhantomData;

use laravel::http::{Middleware, Next, UploadedFile};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rules, ValidatesRequest};

use super::relation_managers::{check_row_action, offers};
use super::relation_pages::find_record_page;
use crate::cache_lock::locked;
use crate::export::{owner, owner_key};
use crate::form::{FileRules, Operation, UploadTarget, Wording, keep_upload, pending_upload_bytes, upload_rules};
use crate::hash::cache_key;
use crate::http::middleware::request_user;
use crate::page::{parse_record_page_path, record_page_path};
use crate::panel::AnyPanel;
use crate::relation_manager::{ManagerAction, bind_for};
use crate::resource::{RunsOn, outside_trash};
use crate::schema::{BuiltinActionName, UploadToken};
use crate::{Panel, collaboration};
use crate::{PanelId, PanelUser};

// `StoreUpload::rules` reads them there, as it doesn't know the panel's user type.
const FILE_RULES: &str = "halogen.upload.rules";

const UPLOAD_LIMIT: Limit = Limit::per_minute(60);

const QUOTA_LOCK_SECONDS: i64 = 30;

#[laravel::query]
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
        // The route's `AuthorizeUpload` checked that the user may write the field.
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let file: FileRules = laravel::context::get_hidden(FILE_RULES).unwrap_or_default();
        let rules = rules.field("file", file.rules(&Wording::current().await));
        // The messages name the field by its label, as the save's do, rather than by the request's `file`.
        Ok(match file.label() {
            Some(label) => rules.label("file", label),
            None => rules,
        })
    }
}

// What `AuthorizeUpload` found the upload is for, which the handler keeps the file under.
#[derive(Clone)]
struct Authorized {
    target: UploadTarget,
    field: String,
    document: Option<String>,
}

// The route's middleware, which counts the upload and asks what the field's save or run would, such as the policy's
// `create` or `update`, from the query string before the body, so that a user whom the target refuses sends no file.
pub(crate) struct AuthorizeUpload<U, I>(PhantomData<fn() -> (U, I)>);

impl<U, I> AuthorizeUpload<U, I> {
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<U: PanelUser, I: PanelId> Middleware for AuthorizeUpload<U, I> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            let panel = laravel::resolve::<Panel<U, I>>().await?;
            let user = request_user::<U>(&request).await?.ok_or_else(|| laravel::abort(403))?;
            rate_limit::attempt(&format!("halogen.uploads:{}", owner(&user)), UPLOAD_LIMIT).await??;
            let upload: UploadFor = request.query().await?;
            let (authorized, rules) = crate::macro_support::boxed(|| authorize(&panel, &user, upload)).await?;
            laravel::context::add_hidden(FILE_RULES, rules);
            request.extensions_mut().insert(authorized);
            Ok(next.run(request).await)
        })
    }
}

async fn authorize<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    upload: UploadFor,
) -> laravel::Result<(Authorized, FileRules)> {
    let mut document = None;
    let (target, rules) = match (&upload.resource, &upload.page) {
        (Some(path), None) if let Some((owner, relation)) = path.rsplit_once("/relations/") => {
            // The actions of a manager take no file.
            laravel::abort_if(upload.action.is_some(), 404)?;
            manager_upload(panel, user, (owner, relation), upload.record.as_deref(), &upload.field).await?
        }
        (Some(slug), None) => {
            let resource = panel.resource_at(user, slug).await?;
            let rules = match &upload.action {
                Some(action) => {
                    let on = upload.record.as_deref().map_or(RunsOn::NoRecord, RunsOn::Record);
                    let form = resource.actions().action_form(user, on, action).await?;
                    form.upload_rules(user, &upload.field, Operation::Create).await?
                }
                None => {
                    let fields = resource.schema().form_fields();
                    let operation = match &upload.record {
                        Some(key) => {
                            resource
                                .authorization()
                                .owner(user, crate::ResourcePage::Edit(key))
                                .await?;
                            let shared = fields.iter().any(|field| {
                                field.name() == upload.field && collaboration::sync::is_collaborative(field)
                            });
                            if shared && panel.features.collaboration_drafts.is_some() {
                                let (_, _, key) =
                                    collaboration::sync::join(panel, user, slug, key, &upload.field).await?;
                                document = Some(key);
                            }
                            Operation::Edit
                        }
                        None if resource.authorization().can_create(user).await? => Operation::Create,
                        None => return Err(laravel::abort(403)),
                    };
                    let access = resource.schema().field_access(user).await?;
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
                let rules = page.upload_rules(user, upload.action.as_deref(), &upload.field).await?;
                let target = match upload.action {
                    Some(action) => UploadTarget::PageAction(slug.clone(), action),
                    None => UploadTarget::Page(slug.clone()),
                };
                (target, rules)
            }
            None if upload.action.is_none() => record_page_upload(panel, user, slug, &upload.field).await?,
            None => return Err(laravel::abort(404)),
        },
        _ => return Err(laravel::abort(404)),
    };
    let authorized = Authorized {
        target,
        field: upload.field,
        document,
    };
    Ok((authorized, rules))
}

// Checks what the Create or the Edit of the manager's row would, whose save looks for the token under the related
// resource's slug.
async fn manager_upload<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    (owner, relation): (&str, &str),
    record: Option<&str>,
    field: &str,
) -> laravel::Result<(UploadTarget, FileRules)> {
    let (slug, key) = owner.rsplit_once('/').ok_or_else(|| laravel::abort(404))?;
    let decode = |segment: &str| {
        percent_encoding::percent_decode_str(segment)
            .decode_utf8()
            .map(Cow::into_owned)
            .map_err(|_| laravel::abort(404))
    };
    let (key, relation) = (decode(key)?, decode(relation)?);
    let action = match record {
        Some(_) => BuiltinActionName::Edit.as_str(),
        None => ManagerAction::Create.name(),
    };
    let manager = bind_for(panel, user, slug, (&key, &relation), action).await?;
    let operation = if let Some(record) = record {
        check_row_action(&*manager, user, record, BuiltinActionName::Edit).await?;
        manager.reads().edit_record(user, record).await?;
        Operation::Edit
    } else {
        laravel::abort_unless(offers(&manager.header_actions_for(user).await?, action), 403)?;
        Operation::Create
    };
    let access = manager.schema().field_access(user).await?;
    let rules = upload_rules(&manager.schema().form_fields(), &access, field, operation)?;
    Ok((UploadTarget::Resource(manager.identity().slug().to_owned()), rules))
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
    let owner = outside_trash(&*resource, owner)?;
    let rules = record_page.upload_rules(user, &owner, field).await?;
    let target = UploadTarget::RecordPage(record_page_path(slug, &key, page));
    Ok((target, rules))
}

// The token binds to the target, the field's path and the session, so that no other form and no other user's save
// takes it.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Json<UploadToken>> {
    let Authorized {
        target,
        field,
        document,
    } = request
        .extension::<Authorized>()
        .cloned()
        .ok_or_else(|| laravel::abort(404))?;
    let owner = owner(&user);
    let file: StoreUpload = request.validate().await?;
    let files = panel.files.disk.as_deref();
    let keep = async || keep_upload(files, &owner, &target, &field, &file.file, document.clone()).await;
    let Some(max) = panel.files.max_pending_upload_bytes else {
        return Ok(Json(UploadToken { token: keep().await? }));
    };
    // The user's uploads take turns between the count and the write, so that several at once can't
    // each count the same pending bytes and together pass the quota.
    let turn = cache_key("halogen.uploads.quota", &[&owner_key(&owner)]);
    let token = locked(&turn, QUOTA_LOCK_SECONDS, async || {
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
