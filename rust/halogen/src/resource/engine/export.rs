use std::collections::HashMap;

use laravel::stream::{BoxStream, TryStreamExt, try_stream};
use serde_json::Value;

use super::ResourceEngine;
use super::model::ModelFacts;
use super::order::{RelatedTrash, Sort};
use super::query::ModelQuery;
use super::records::Records;
use super::search::{filtered, with_keys, without_keys};
use crate::export::{CHUNK_SIZE, Export, ExportRequest, ExportSpec, QueuedExport};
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
    Box::pin(async move {
        let (model, viewer) = (engine.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let (sheet, format) = action.choose(&table, &request, viewer).await?;
        request.query = validate_filters(&table, request.query).await?;
        let shown = sheet.names();
        let matching = exported(&*engine, &table, &request).await?;
        let rows = Trace::new(engine.slug(), "export").query(matching.count()).await?;
        // Pages rather than a cursor, which reads no relation and holds its connection until it ends, so that the
        // relation columns load with each page.
        let trash = RelatedTrash::read(model, viewer).await?;
        let sort = Sort::of(model, &table, &request.query, trash)?;
        let pages = sorted_pages(
            Pages {
                model,
                matching,
                shown: shown.clone(),
                trash: sort.trash.clone(),
                slug: engine.slug().to_owned(),
            },
            sort,
            action.row_cap(),
        );
        let attributes = move |record: &ErasedRecord<'_>| model.shown_attributes(record, &shown);
        Ok(action.prepare((sheet, format), rows, request, pages, attributes))
    })
}

/// `export` with its records frozen: their keys, in the list's order, which one query reads, split
/// into ranges of [`RANGE_ROWS`](crate::export::RANGE_ROWS), one for each job.
pub fn plan_export<'a>(engine: Box<dyn ResourceEngine + 'a>, export: QueuedExport) -> BoxFuture<'a, QueuedExport> {
    Box::pin(async move {
        let (model, viewer) = (engine.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let mut request = export.request().clone();
        request.query = validate_filters(&table, request.query).await?;
        let trash = RelatedTrash::read(model, viewer).await?;
        let sort = Sort::of(model, &table, &request.query, trash)?;
        let matching = exported(&*engine, &table, &request).await?;
        let keys = sort.apply(matching)?.select_column(model.key_column());
        export.freeze(model.stream_keys(&keys)).await
    })
}

/// Writes the rows of `export`'s range `chunk`.
pub fn export_chunk<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    action: &'a ExportSpec,
    export: &'a QueuedExport,
    chunk: u64,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        let (model, viewer) = (engine.model(), engine.viewer());
        let table = viewer.table(engine.table()).await?;
        let sheet = export.sheet(action.sheet(&table, &export.request().options)?)?;
        let shown = sheet.names();
        let mut request = export.request().clone();
        request.query = validate_filters(&table, request.query).await?;
        let pages = Pages {
            model,
            matching: exported(&*engine, &table, &request).await?,
            shown: shown.clone(),
            trash: RelatedTrash::read(model, viewer).await?,
            slug: engine.slug().to_owned(),
        };
        let pages = frozen_pages(pages, export.keys(chunk).await?);
        let attributes = move |record: &ErasedRecord<'_>| model.shown_attributes(record, &shown);
        export.write_part(chunk, sheet, pages, attributes).await
    })
}

// The records that `request` exports: those that its query's search, filters and tab select, or of those, the selected
// ones.
async fn exported(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    request: &ExportRequest,
) -> laravel::Result<ModelQuery> {
    let (matching, _) = filtered(engine, table, &request.query).await?;
    let limit = engine.table().selection_limit();
    match &request.keys {
        None => Ok(without_keys(engine.model(), matching, &request.except, limit)),
        Some(keys) if keys.len() as u64 > limit => Err(laravel::abort(422)),
        Some(keys) => Ok(with_keys(engine.model(), matching, keys)),
    }
}

// What the pages of an export read: the records of `matching`, with the relations of the `shown` columns and their
// aggregates without the related records in `trash`.
struct Pages {
    model: &'static ModelFacts,
    matching: ModelQuery,
    shown: Vec<&'static str>,
    trash: RelatedTrash,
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
        let Pages { model, matching, shown, trash, slug } = pages;
        for wanted in keys.chunks(CHUNK_SIZE as usize) {
            let wanted_keys = wanted.iter().filter_map(|key| model.decode_key(key)).collect::<Vec<_>>();
            let page = model
                .with_relations(matching.clone(), &shown, &trash)
                .filter(model.key_column().is_in(wanted_keys))
                .get();
            let found = Trace::new(&slug, "export").query(page).await?;
            let mut indexes = HashMap::with_capacity(found.len());
            for (index, record) in found.iter(&slug).enumerate() {
                indexes.insert(model.key_text(&model.key_of(&record)?), index);
            }
            let order: Vec<usize> = wanted.iter().filter_map(|key| indexes.remove(&model.key_text(key))).collect();
            yield found.arranged(&order);
        }
    })
}
