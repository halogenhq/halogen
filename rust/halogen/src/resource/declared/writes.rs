use std::ops::Range;

use laravel::auth::Access;
use laravel::workflow::RunId;
use serde_json::{Map, Value};

use super::{DeclaredResource, ResourceExports, ResourceImports, ResourceWrites};
use crate::dialog_options::OptionsForm;
use crate::events::FieldChange;
use crate::export::{Export, ExportRequest, ExportSpec, QueuedExport};
use crate::form::FormSpec;
use crate::import::{ImportedRow, Importer, QueuedImport};
use crate::macro_support::{
    SavedRecord, Trace, Update, Writing, export, export_chunk, has_imported_rows_table, import_row, imported_lines,
    plan_export, prune_imported_rows, restorable, restore_key, store, update, written_by,
};
use crate::resource::engine::deletes::may_restore;
use crate::resource::engine::model::ModelFacts;
use crate::resource::engine::writes::{EditForm, preview_store, preview_update};
use crate::resource::{BoxFuture, ErasedRecord, Preview, Reordering, ResourceAbility, Write};
use crate::{PanelUser, Resource};

impl<U: PanelUser> DeclaredResource<'_, U> {
    async fn export_access(&self, user: &U) -> laravel::Result<Access> {
        let ability = ResourceAbility::Export;
        match self.related_resource() {
            Some(related) => Ok(Access::from(
                related.authorization().policy_allows(user, ability, false).await?,
            )),
            None => self.policy()?.resource_access(user, ability, false).await,
        }
    }

    fn authorized_export<'a>(&'a self, user: &'a U) -> BoxFuture<'a, &'a ExportSpec> {
        Box::pin(async move {
            let Some(spec) = &self.parts.export else {
                return Err(laravel::abort(404));
            };
            Trace::new(self.slug(), "export")
                .authorize(self.export_access(user))
                .await?
                .authorize()?;
            Ok(spec)
        })
    }
}

// A store's records have no table of imported rows.
fn no_imports(slug: &str) -> laravel::Error {
    laravel::Error::msg(format!("the resource `{slug}` imports none of its records"))
}

impl<U: PanelUser> ResourceWrites<U> for DeclaredResource<'_, U> {
    fn store<'a>(
        &'a self,
        user: &'a U,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, SavedRecord> {
        let writer = Box::new(Writing::new(user, related));
        store(self.engine(Some(user)), writer, &self.parts.form, write)
    }

    fn store_with_form<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, SavedRecord> {
        let writer = Box::new(Writing::new(user, related));
        store(self.engine(Some(user)), writer, form, write)
    }

    fn update<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Update> {
        let writer = Box::new(Writing::new(user, related));
        update(self.engine(Some(user)), writer, key, write)
    }

    fn preview<'a>(
        &'a self,
        user: &'a U,
        key: Option<&'a str>,
        write: Write,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Preview> {
        let writer = Box::new(Writing::new(user, related));
        match key {
            Some(key) => preview_update(self.engine(Some(user)), writer, key, write),
            None => preview_store(self.engine(Some(user)), writer, &self.parts.form, write),
        }
    }

    fn delete_model<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        self.typed.delete_model(user, record)
    }

    fn edit_form(&self) -> Option<EditForm<'_>> {
        Some(DeclaredResource::edit_form(self))
    }

    fn has_soft_deletes(&self) -> bool {
        self.parts.model.is_some_and(|model| model.deleted_at.is_some())
    }

    fn untrashed(&self) -> Option<laravel::db::Condition> {
        self.parts
            .model
            .and_then(ModelFacts::deletion_time)
            .map(|deleted_at| deleted_at.is_null())
    }

    fn changes(&self, before: &ErasedRecord<'_>, after: &ErasedRecord<'_>) -> laravel::Result<Vec<FieldChange>> {
        self.edit_form().changes(Some(before), Some(after))
    }

    fn title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        self.reported_title(record)
    }

    fn restorable<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        if !self.has_soft_deletes() {
            return Box::pin(async { Ok(Vec::new()) });
        }
        restorable(self.engine(Some(user)), keys)
    }

    fn may_restore<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, bool> {
        if !self.has_soft_deletes() {
            return Box::pin(async { Ok(false) });
        }
        may_restore(self.engine(Some(user)), keys)
    }

    fn restore<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        if !self.has_soft_deletes() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        restore_key(self.engine(Some(user)), written_by(user), key)
    }

    fn reorder<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Reordering> {
        self.put_in_order(user, input, related)
    }
}

impl<U: PanelUser> ResourceExports<U> for DeclaredResource<'_, U> {
    fn export<'a>(&'a self, user: &'a U, request: ExportRequest) -> BoxFuture<'a, Option<Export>> {
        Box::pin(async move {
            if self.parts.export.is_none() {
                return Ok(None);
            }
            let spec = self.authorized_export(user).await?;
            Ok(Some(export(self.engine(Some(user)), spec, request).await?))
        })
    }

    fn queue_export<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()> {
        self.typed.queue_export(user, export)
    }

    fn queue_export_batch<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            Trace::new(self.slug(), "export")
                .authorize(self.export_access(user))
                .await?
                .authorize()?;
            let export = plan_export(self.engine(Some(user)), export).await?;
            self.typed.queue_export_batch(user, export).await
        })
    }

    fn export_chunk<'a>(&'a self, user: &'a U, export: &'a QueuedExport, chunk: u64) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let spec = self.authorized_export(user).await?;
            export_chunk(self.engine(Some(user)), spec, export, chunk).await
        })
    }

    fn options_form(&self) -> Option<&OptionsForm> {
        self.parts.export.as_ref().and_then(ExportSpec::options_form)
    }

    fn export_file_disk(&self) -> Option<&str> {
        self.parts.export.as_ref().and_then(ExportSpec::file_disk_name)
    }

    fn export_content_type(&self, extension: &str) -> Option<&'static str> {
        self.parts
            .export
            .as_ref()
            .and_then(|export| export.file_content_type(extension))
    }

    fn has_queued_export(&self) -> bool {
        self.parts.export.as_ref().is_some_and(ExportSpec::can_queue)
    }
}

impl<U: PanelUser> ResourceImports<U> for DeclaredResource<'_, U> {
    fn importer(&self) -> Option<&Importer> {
        self.parts.import.as_ref()
    }

    fn import_row_filling<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        fills: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        imported: Option<ImportedRow<'a>>,
    ) -> BoxFuture<'a, bool> {
        let Some(importer) = &self.parts.import else {
            return Box::pin(async { Err(laravel::abort(404)) });
        };
        let writer = Box::new(Writing::new(user, related));
        let update_only = importer.is_update_only();
        import_row(
            self.engine(Some(user)),
            writer,
            importer,
            update_only,
            (input, fills),
            imported,
        )
    }

    fn imported_lines<'a>(&'a self, import: &'a str, lines: Range<u64>) -> BoxFuture<'a, Vec<u64>> {
        match self.parts.model {
            Some(model) => imported_lines(model, import, lines),
            None => Box::pin(async { Err(no_imports(self.slug())) }),
        }
    }

    fn prune_imported_rows<'a>(&'a self, imports: &'a [String]) -> BoxFuture<'a, ()> {
        match self.parts.model {
            Some(model) => prune_imported_rows(model, imports),
            None => Box::pin(async { Ok(()) }),
        }
    }

    fn queue_import<'a>(&'a self, user: &'a U, import: QueuedImport) -> BoxFuture<'a, RunId> {
        self.typed.queue_import(user, import)
    }

    fn has_imported_rows_table(&self) -> BoxFuture<'_, bool> {
        match self.parts.model {
            Some(model) => has_imported_rows_table(model),
            None => Box::pin(async { Ok(false) }),
        }
    }

    fn imported_rows_connection(&self) -> Option<&'static str> {
        self.parts.model.and_then(|model| model.connection)
    }
}
