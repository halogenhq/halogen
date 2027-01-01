use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};

use laravel::db::col;
use laravel::time::ToSpan;
use serde_json::{Map, Value};

use super::ResourceEngine;
use super::finders::{RecordNotLocked, only};
use super::model::ModelFacts;
use super::writer::Writer;
use super::writes::{store_record, transaction, update_record};
use crate::import::{IMPORTED_ROWS_TABLE, ImportedRow, Importer, RECORD_LOCK_SECONDS, record_lock};
use crate::resource::{BoxFuture, Write, WriteKind};

/// Writes a row of an import, `input`, through `importer`: it updates the record that the row's
/// resolving column finds, or else creates one, with `fills` too, unless the import updates alone. False for a row that
/// wrote nothing. A row of a queued import, `imported`, is recorded with its write, so that a chunk
/// that runs again skips it.
pub fn import_row<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    writer: Box<dyn Writer + 'a>,
    importer: &'a Importer,
    update_only: bool,
    (input, fills): (Map<String, Value>, Map<String, Value>),
    imported: Option<ImportedRow<'a>>,
) -> BoxFuture<'a, bool> {
    Box::pin(async move {
        let (engine, writer) = (&*engine, &*writer);
        let query = engine.query()?;
        let model = query.model();
        let form = engine.edit_form().form;
        let mut input = input;
        // The value of the column that resolves the row's record, as the form's field writes it, such as an address
        // lowercased.
        let resolve = importer.resolve_column().and_then(|name| {
            let value = input.get(name).cloned().unwrap_or(Value::Null);
            let value = match form.fields().find(|field| field.name() == name) {
                Some(field) => field.dehydrate_state(value),
                None => value,
            };
            // An empty text names no record, even beside one whose column holds one.
            if value.as_str() == Some("") {
                return None;
            }
            model.literal(name, value.clone()).map(|literal| (name, value, literal))
        });
        // Rows of chunks that run at once, and of imports that overlap, find and write their record one at a time, so
        // that two rows of one record create it once. The lock is taken before the row's transaction and outlives its
        // commit.
        let lock = match &resolve {
            Some((name, value, _)) => Some(record_lock(engine.slug(), name, value)?),
            None => None,
        };
        // Boxed, as the transaction's closure holds it: on the `sync` queue the whole run nests inside the request
        // that starts it, and the stack holds every level of it.
        let write = Box::pin(async move {
            let resolved = match resolve {
                Some((name, _, literal)) => {
                    only(query.scoped().filter(model.column(name).eq(literal)), engine.slug()).await?
                }
                None => None,
            };
            match resolved {
                Some(record) => {
                    // The update writes the file's columns alone, and the record keeps the rest.
                    let key = model.record().route_key_of(&record)?;
                    update_record(engine, writer, &key, Write::unversioned(WriteKind::Import, input)).await?;
                }
                None if update_only => return Ok(false),
                None => {
                    importer.fill(&mut input);
                    input.extend(fills);
                    store_record(engine, writer, form, Write::unversioned(WriteKind::Import, input)).await?;
                }
            }
            laravel::Result::Ok(true)
        });
        let recorded = async move || match imported {
            None => write.await,
            Some(imported) => {
                transaction(engine.source(), true, async move || {
                    let written = write.await?;
                    if written {
                        model
                            .connection()?
                            .table(IMPORTED_ROWS_TABLE)
                            .insert(laravel::db::values! {
                                import_id: imported.import,
                                line: i64::try_from(imported.line).unwrap_or(i64::MAX),
                            })
                            .await?;
                    }
                    Ok(written)
                })
                .await
            }
        };
        match &lock {
            Some(lock) => {
                let is_held = &AtomicBool::new(false);
                let locked = lock.block(RECORD_LOCK_SECONDS.seconds()).get(async move || {
                    is_held.store(true, Ordering::Relaxed);
                    recorded().await
                });
                locked.await.map_err(|error| {
                    if is_held.load(Ordering::Relaxed) {
                        error
                    } else {
                        RecordNotLocked(error).into()
                    }
                })
            }
            None => recorded().await,
        }
    })
}

/// The lines among `lines` of the import `import` that its rows' writes recorded.
pub fn imported_lines<'a>(model: &'a ModelFacts, import: &'a str, lines: Range<u64>) -> BoxFuture<'a, Vec<u64>> {
    Box::pin(async move {
        let line = |line: u64| i64::try_from(line).unwrap_or(i64::MAX);
        let written: Vec<i64> = model
            .connection()?
            .table(IMPORTED_ROWS_TABLE)
            .filter(col("import_id").eq(import))
            .filter(col("line").ge(line(lines.start)))
            .filter(col("line").lt(line(lines.end)))
            .pluck("line")
            .await?;
        Ok(written
            .into_iter()
            .filter_map(|line| u64::try_from(line).ok())
            .collect())
    })
}

/// Deletes the record of the rows of `imports`.
pub fn prune_imported_rows<'a>(model: &'a ModelFacts, imports: &'a [String]) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        model
            .connection()?
            .table(IMPORTED_ROWS_TABLE)
            .filter(col("import_id").is_in(imports.iter().map(String::as_str)))
            .delete()
            .await?;
        Ok(())
    })
}

/// Whether the model's connection has the table of the imports' rows.
pub fn has_imported_rows_table(model: &ModelFacts) -> BoxFuture<'_, bool> {
    Box::pin(async move { model.connection()?.schema().has_table(IMPORTED_ROWS_TABLE).await })
}
