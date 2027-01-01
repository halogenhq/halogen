use laravel::db;
use laravel::pagination::Paginator;

use super::ResourceEngine;
use super::conditions::condition;
use super::model::ModelFacts;
use super::pages::{Listing, counts};
use super::query::ModelQuery;
use super::records::Records;
use crate::resource::TableQuery;
use crate::schema::props::BoardColumnRecords;
use crate::table::TableSpec;
use crate::table::board::{Lane, LaneColumn};

/// The columns of a board, or the rows of a planner, for the viewer.
pub(super) async fn lanes(engine: &dyn ResourceEngine, column: &LaneColumn) -> laravel::Result<Vec<Lane>> {
    let related = match column.relationship() {
        Some(options) => engine.viewer().related_options(options).await?,
        None => Vec::new(),
    };
    Ok(column.lanes(related))
}

/// The `records` that one of `lanes` holds, so that a selection of every match has none that the layout leaves out.
pub(super) fn on_lanes(model: &ModelFacts, records: ModelQuery, column: &LaneColumn, lanes: &[Lane]) -> ModelQuery {
    let held = lanes
        .iter()
        .filter_map(|lane| condition(model, column.constraint(lane)));
    records.filter(db::any(held.collect::<Vec<_>>()))
}

/// The first records of each of `lanes`, a board's columns, one after another, on one page, with how many each holds.
pub(super) async fn read(
    table: &TableSpec,
    query: &TableQuery,
    column: &LaneColumn,
    lanes: Vec<Lane>,
    listing: &Listing<'_>,
) -> laravel::Result<(Records, Paginator<()>, Vec<BoardColumnRecords>)> {
    let model = listing.model;
    let conditions: Vec<_> = lanes
        .iter()
        .map(|lane| condition(model, column.constraint(lane)).unwrap_or_else(|| db::any(Vec::<db::Condition>::new())))
        .collect();
    let matching = conditions
        .iter()
        .map(|condition| listing.matching.clone().filter(condition.clone()))
        .collect();
    let totals = if lanes.is_empty() {
        Vec::new()
    } else {
        counts(model, matching, table.counts_up_to()).await?
    };
    let mut records = model.record().no_records();
    if !table.is_paginated() {
        // In the table's own order, which a reorder keeps.
        records = listing.first(None, table.per_page(None)).await?;
    } else {
        let size = table.per_page(query.per_page);
        let mut left = table.selection_limit();
        for ((lane, condition), total) in lanes.iter().zip(conditions).zip(&totals) {
            let key = lane.value.as_deref().unwrap_or_default();
            let limit = query.limits.get(key).copied().unwrap_or(size).min(left);
            if limit > 0 && *total > 0 {
                let read = listing.first(Some(condition), limit).await?;
                left -= read.len() as u64;
                records.append(read);
            }
        }
    }
    let total = totals.iter().sum();
    let items = vec![(); records.len()];
    let columns = lanes
        .into_iter()
        .zip(totals)
        .map(|(lane, total)| BoardColumnRecords {
            value: lane.value,
            label: lane.label,
            total,
        })
        .collect();
    Ok((records, Paginator::new(items, total, total.max(1), 1), columns))
}
