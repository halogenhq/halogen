use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use serde_json::Value;

use super::ResourceEngine;
use super::model::ModelFacts;
use super::order::{ShownRelated, Sort};
use super::pages::by_keys;
use super::query::ModelQuery;
use super::records::Records;
use super::search::{filtered, with_keys, without_keys};
use crate::export::{CHUNK_SIZE, Export, ExportRequest, ExportSpec, QueuedExport, Sheet};
use crate::form::translatable::{self, in_list_locale};
use crate::macro_support::validate_filters;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::table::TableSpec;
use crate::trace::Trace;

/// The export that `request` asks of `action`, for a viewer who may export the records.
pub fn export<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    action: &'a ExportSpec,
    mut request: ExportRequest,
) -> BoxFuture<'a, Export> {
    let locale = request.query.locale.clone();
    let work = async move {
        let (model, viewer) = (engine.query()?.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let (sheet, format) = action.choose(&table, &request, viewer).await?;
        request.query = validate_filters(&table, request.query, viewer).await?;
        let shown = sheet.names();
        let matching = exported(&*engine, &table, &request).await?;
        let rows = Trace::new(engine.slug(), "export").query(matching.count()).await?;
        // Pages rather than a cursor, which reads no relation and holds its connection until it ends, so that the
        // relation columns load with each page.
        let related = ShownRelated::read(model, viewer).await?;
        let sort = Sort::of(model, &table, &request.query, related.clone())?;
        let pages = sorted_pages(
            Pages {
                model,
                matching,
                shown: shown.clone(),
                related: related.clone(),
                slug: engine.slug().to_owned(),
            },
            sort,
            action.row_cap(),
        );
        let attributes = localized_attributes(model, &sheet, shown, related).await;
        Ok(action.prepare((sheet, format), rows, request, pages, attributes))
    };
    Box::pin(async move { in_list_locale(locale.as_deref(), work).await })
}

/// `export` with its records frozen: their keys, in the list's order, which one query reads, split
/// into ranges of [`RANGE_ROWS`](crate::export::RANGE_ROWS), one for each job.
pub fn plan_export<'a>(engine: Box<dyn ResourceEngine + 'a>, export: QueuedExport) -> BoxFuture<'a, QueuedExport> {
    let locale = export.request().query.locale.clone();
    let work = async move {
        let (model, viewer) = (engine.query()?.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let mut request = export.request().clone();
        request.query = validate_filters(&table, request.query, viewer).await?;
        let related = ShownRelated::read(model, viewer).await?;
        let sort = Sort::of(model, &table, &request.query, related)?;
        let matching = exported(&*engine, &table, &request).await?;
        let keys = sort.apply(matching)?.select_column(model.key_column());
        export.freeze(model.stream_keys(&keys)).await
    };
    Box::pin(async move { in_list_locale(locale.as_deref(), work).await })
}

/// Writes the rows of `export`'s range `chunk`.
pub fn export_chunk<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    action: &'a ExportSpec,
    export: &'a QueuedExport,
    chunk: u64,
) -> BoxFuture<'a, ()> {
    let work = async move {
        let (model, viewer) = (engine.query()?.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let sheet = export.sheet(action.sheet(&table, &export.request().options)?)?;
        let shown = sheet.names();
        let mut request = export.request().clone();
        request.query = validate_filters(&table, request.query, viewer).await?;
        let related = ShownRelated::read(model, viewer).await?;
        let pages = Pages {
            model,
            matching: exported(&*engine, &table, &request).await?,
            shown: shown.clone(),
            related: related.clone(),
            slug: engine.slug().to_owned(),
        };
        let pages = frozen_pages(pages, export.keys(chunk).await?);
        let attributes = localized_attributes(model, &sheet, shown, related).await;
        export.write_part(chunk, sheet, pages, attributes).await
    };
    Box::pin(in_list_locale(export.request().query.locale.as_deref(), work))
}

// A record's JSON with the values of `shown`, its relation columns among them, and each of a translatable column's maps
// as the panel's driver reads it in the sheet's locales, through the model's accessor.
async fn localized_attributes(
    model: &'static ModelFacts,
    sheet: &Sheet,
    shown: Vec<&'static str>,
    related: ShownRelated,
) -> impl Fn(&ErasedRecord<'_>) -> laravel::Result<Value> + Send + 'static {
    let localized = sheet.localized_columns();
    let driver = if localized.is_empty() {
        None
    } else {
        translatable::driver().await
    };
    move |record: &ErasedRecord<'_>| {
        let mut attributes = model.shown_attributes(record, &shown, &related)?;
        if let (Some(driver), Value::Object(attributes)) = (&driver, &mut attributes) {
            translatable::localize(attributes, record, &localized, &**driver)?;
        }
        Ok(attributes)
    }
}

// The records that `request` exports: those that its query's search, filters and tab select, or of those, the selected
// ones.
async fn exported(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    request: &ExportRequest,
) -> laravel::Result<ModelQuery> {
    let (matching, _) = filtered(engine, table, &request.query).await?;
    let (model, limit) = (engine.query()?.model(), engine.table().selection_limit());
    match &request.keys {
        None if request.except.len() as u64 > limit => Err(laravel::abort(422)),
        None => Ok(without_keys(model, matching, &request.except)),
        Some(keys) if keys.len() as u64 > limit => Err(laravel::abort(422)),
        Some(keys) => Ok(with_keys(model, matching, keys)),
    }
}

// What the pages of an export read: the records of `matching`, with the relations of the `shown` columns and their
// aggregates of the records that `related` leaves.
struct Pages {
    model: &'static ModelFacts,
    matching: ModelQuery,
    shown: Vec<&'static str>,
    related: ShownRelated,
    slug: String,
}

// The pages of the first `row_cap` records in `sort`'s order: one query sorts them and reads their keys, and each page
// then loads its records by key.
fn sorted_pages(pages: Pages, sort: Sort<'static>, row_cap: u64) -> BoxStream<'static, laravel::Result<Records>> {
    Box::pin(try_stream! {
        let keys = sort
            .apply(pages.matching.clone())?
            .limit(row_cap)
            .select_column(pages.model.key_column());
        let keys = Trace::new(&pages.slug, "export").query(pages.model.get_keys(&keys)).await?;
        let mut pages = frozen_pages(pages, keys);
        while let Some(page) = pages.try_next().await? {
            yield page;
        }
    })
}

// The pages of the records whose keys are `keys`, in that order. A record that left `matching` since, as one deleted,
// out of the user's scope or of the export's filters now, is left out.
fn frozen_pages(pages: Pages, keys: Vec<Value>) -> BoxStream<'static, laravel::Result<Records>> {
    Box::pin(try_stream! {
        let Pages { model, matching, shown, related, slug } = pages;
        for wanted in keys.chunks(CHUNK_SIZE as usize) {
            let records = model.with_relations(matching.clone(), &shown, &related);
            let mut records = Trace::new(&slug, "export").query(by_keys(model, records, wanted)).await?;
            model.load_relations(&mut records, &shown, &related).await?;
            yield records;
        }
    })
}
