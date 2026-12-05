use laravel::cache;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rules, ValidatesRequest};
use serde::Serialize;

use crate::Panel;
use crate::export::owner;
use crate::form::{FileRules, Operation, keep_upload, pending_upload_bytes};
use crate::http::PanelUser;
use crate::resource::RecordPage;

/// The context key of the rules that the upload's field checks it with, which `StoreUpload::rules`
/// reads, as it doesn't know the panel's user type.
const FILE_RULES: &str = "halogen.upload.rules";

/// Uploads one user sends a minute, as Livewire throttles its temporary uploads.
const UPLOAD_LIMIT: Limit = Limit::per_minute(60);

/// How long one of a user's uploads holds their quota's lock at most, and how long the next waits.
const QUOTA_LOCK_SECONDS: i64 = 30;

/// Which file field of which resource an upload is for, and on the edit page, which record.
#[laravel::input]
pub struct UploadTarget {
    resource: String,
    field: String,
    /// The route key of the record that the edit page edits. None on the create page.
    record: Option<String>,
}

/// The uploaded file, which the field's rules validate.
#[laravel::input]
pub struct StoreUpload {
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
        Ok(rules.field("file", file.rules()))
    }
}

/// The token of an upload, which the form submits in the file's place.
#[derive(Serialize)]
pub struct UploadToken {
    token: String,
}

/// Uploads a file for a file field: `POST {panel}/uploads`, a multipart form of `resource`, the
/// resource's slug, `field`, the field's name, `record`, the route key of the record that the edit
/// page edits, and `file`, answers `{ "token" }` (see [`FileUpload`](crate::form::FileUpload)). The
/// field's rules validate the file, which waits on the panel's files disk until a save of this session
/// stores it.
///
/// The upload is for a create, which the policy's `create` must allow, or with `record`, for an
/// update of that record, which must be in the user's query scope (a `404` otherwise) and which the
/// policy's `update` must allow. The user must also be allowed to change the field on that page: a
/// field hidden from them, or one they may not change, is a `403`. Any other field is a `404`. Each
/// user uploads at most 60 files a minute, and with [`Panel::max_pending_upload_bytes`], holds at
/// most that many bytes in uploads that no save has taken yet: the user's uploads then count and
/// store their files one at a time, through a lock of the application's cache.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Json<UploadToken>> {
    let owner = owner(&user);
    rate_limit::attempt(&format!("halogen.uploads:{owner}"), UPLOAD_LIMIT).await??;
    request.load_input().await?;
    let target: UploadTarget = request.parse()?;
    let resource = panel.find(&target.resource)?;
    let Some(field) = resource
        .form_fields()
        .into_iter()
        .find(|field| field.name() == target.field && field.upload().is_some())
    else {
        return Err(laravel::abort(404));
    };
    let operation = match &target.record {
        Some(key) => {
            resource.owner(&user, key, RecordPage::Edit).await?;
            Operation::Edit
        }
        None if resource.can_create(&user).await? => Operation::Create,
        None => return Err(laravel::abort(403)),
    };
    let (_, access) = resource.form_for(&user).await?;
    if access.is_hidden(field.name()) || access.is_read_only(field.name()) || !field.is_writable_on(operation) {
        return Err(laravel::abort(403));
    }
    let rules = field.upload().map(|upload| upload.rules().clone()).unwrap_or_default();
    laravel::context::add_hidden(FILE_RULES, rules);
    let upload: StoreUpload = request.validate().await?;
    let files = panel.files_disk.as_deref();
    let keep = async || keep_upload(files, &owner, resource.slug(), field.name(), &upload.file).await;
    let Some(max) = panel.max_pending_upload_bytes else {
        return Ok(Json(UploadToken { token: keep().await? }));
    };
    // The user's uploads take turns between the count and the write, so that several at once can't
    // each count the same pending bytes and together pass the quota.
    let token = cache::lock(&format!("halogen.uploads.quota:{owner}"), QUOTA_LOCK_SECONDS.seconds())?
        .block(QUOTA_LOCK_SECONDS.seconds())
        .get(async || {
            if pending_upload_bytes(files, &owner).await? + upload.file.size() > max {
                let message = panel.trans("uploads.quota", &[]);
                return Err(InvalidInput::new().with("file", message).into());
            }
            keep().await
        })
        .await?;
    Ok(Json(UploadToken { token }))
}
