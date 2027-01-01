use std::sync::Arc;

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::form::{FileRules, FormSpec, StoredFiles, Upload, UploadTarget, item_form_fields, with_attribute, word};
use crate::resource::engine::related_values::RelatedFiles;

tokio::task_local! {
    static UPLOADS: Arc<ModalUploads>;
}

/// The file that `token` names among the uploads of the running action's modal, which the run takes.
pub(crate) async fn take(token: &str) -> laravel::Result<Upload> {
    let uploads = UPLOADS.try_with(Arc::clone).map_err(|_| {
        laravel::Error::msg(
            "`Upload::take` takes a file that the running action's modal uploaded through a custom field with \
             `uploads`, and no such action runs here",
        )
    })?;
    uploads.take(token).await
}

/// The files that a run's modal uploaded through its custom fields.
struct ModalUploads {
    fields: Vec<UploadingField>,
    files: RelatedFiles,
}

struct UploadingField {
    // Its path, as `receipt` or a repeater item's `photos.file`, which the upload's token binds to.
    path: String,
    label: String,
    rules: FileRules,
    // What the modal sent for the form's field that holds it.
    sent: String,
}

impl ModalUploads {
    async fn take(&self, token: &str) -> laravel::Result<Upload> {
        for field in &self.fields {
            if let Some(upload) = self.files.take(&field.path, token, Some(&field.rules)).await? {
                return Ok(Upload(upload));
            }
        }
        let holder = self.fields.iter().find(|field| field.sent.contains(token));
        let mut invalid = InvalidInput::new();
        if let Some(field) = holder.or(self.fields.first()) {
            let name = field.path.split('.').next().unwrap_or(&field.path);
            invalid.add(name, with_attribute(&word("validation.in").await, &field.label));
        }
        Err(invalid.into())
    }
}

/// What a run may take of its modal's uploads: nothing without a custom field that uploads.
pub(super) struct Taking(Option<Arc<ModalUploads>>);

impl Taking {
    /// The uploads that the modal of `form` made for `target`, which `values`, its input, names.
    pub(super) fn of(form: Option<&FormSpec>, target: Option<&UploadTarget>, values: &Map<String, Value>) -> Self {
        let (Some(form), Some(target)) = (form, target) else {
            return Self(None);
        };
        let fields: Vec<_> = form
            .fields()
            .map(|field| (field.name().to_owned(), field))
            .chain(item_form_fields(form.fields()))
            .filter_map(|(path, field)| {
                let rules = field.related_uploads()?.clone();
                let sent = path.split('.').next().and_then(|name| values.get(name));
                Some(UploadingField {
                    label: field.field_rules().attribute(&field.label()),
                    rules,
                    sent: sent.map(Value::to_string).unwrap_or_default(),
                    path,
                })
            })
            .collect();
        Self((!fields.is_empty()).then(|| {
            Arc::new(ModalUploads {
                fields,
                files: RelatedFiles::new(target.clone()),
            })
        }))
    }

    /// Runs `run`, which may take the uploads, and hands those that it took to `files`, which end as the run does.
    pub(super) async fn during<T>(self, files: &mut StoredFiles, run: impl Future<Output = T>) -> T {
        let Some(uploads) = self.0 else {
            return run.await;
        };
        let ran = UPLOADS.scope(Arc::clone(&uploads), run).await;
        uploads.files.settle_with(files);
        ran
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_upload_outside_an_action_that_takes_files_is_an_error_of_the_program() {
        let error = take("token").await.unwrap_err();
        assert!(error.to_string().contains("no such action runs here"), "{error}");
        let mut files = StoredFiles::default();
        let taken = Taking::of(None, None, &Map::new())
            .during(&mut files, take("token"))
            .await;
        assert!(taken.is_err(), "a modal without such a field takes none");
    }
}
