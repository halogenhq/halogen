use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use serde::Serialize;

use crate::Panel;
use crate::form::{FileRules, Operation, keep_upload};
use crate::http::PanelUser;

/// The context key of the rules that the upload's field checks it with, which `StoreUpload::rules`
/// reads, as it doesn't know the panel's user type.
const FILE_RULES: &str = "halogen.upload.rules";

/// Which file field of which resource an upload is for.
#[laravel::input]
pub struct UploadTarget {
    resource: String,
    field: String,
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
/// resource's slug, `field`, the field's name, and `file`, answers `{ "token" }` (see
/// [`FileUpload`](crate::form::FileUpload)). The field's rules validate the file, which waits on the
/// default disk until a save of this session stores it.
///
/// The user must be allowed to `view_any` or `create` the resource's records, and to change the
/// field: a field hidden from them, or one they may not change, is a `403`. Any other field is a
/// `404`.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Json<UploadToken>> {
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
    let (_, access) = resource.form_for(&user).await?;
    if access.is_hidden(field.name())
        || access.is_read_only(field.name())
        || !(field.is_writable_on(Operation::Create) || field.is_writable_on(Operation::Edit))
    {
        return Err(laravel::abort(403));
    }
    if !resource.can_view_any(&user).await? && !resource.can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    let rules = field.upload().map(|upload| upload.rules().clone()).unwrap_or_default();
    laravel::context::add_hidden(FILE_RULES, rules);
    let upload: StoreUpload = request.validate().await?;
    let token = keep_upload(resource.slug(), field.name(), &upload.file).await?;
    Ok(Json(UploadToken { token }))
}
