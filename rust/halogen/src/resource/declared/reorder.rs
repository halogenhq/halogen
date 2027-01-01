use std::collections::HashMap;

use laravel::db::{AfterCommitError, Direction};
use laravel::validation::{Rule, Rules};
use serde_json::{Map, Value};

use super::{DeclaredResource, Related};
use crate::PanelUser;
use crate::macro_support::{Trace, Writing, table_for};
use crate::model_database::transaction_on;
use crate::resource::engine::ResourceEngine;
use crate::resource::engine::finders::tree_takes;
use crate::resource::engine::writes::{beside, update_record};
use crate::resource::{BoxFuture, ErasedRecord, Reordering, ResourceSchema as _, Update, Write, WriteKind};
use crate::table::ReorderColumn;
use crate::table::tree::Tree;
use crate::version::ExpectedVersion;

// The route keys of a list's records in their new order, and where the one that the user moved is among them, if the
// browser says.
async fn sent_keys(mut input: Map<String, Value>, limit: u64) -> laravel::Result<(Vec<String>, Option<usize>)> {
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    Rules::new()
        .field(
            "keys",
            [Rule::required(), Rule::list(), Rule::distinct(), Rule::max_items(limit)],
        )
        .each_value("keys", [Rule::required(), Rule::string()])
        .field("key", [Rule::string()])
        .nullable("key")
        .validate(&input)
        .await?;
    let keys: Vec<String> = serde_json::from_value(input.remove("keys").unwrap_or_default())?;
    let moved = input.get("key").and_then(Value::as_str);
    let moved = moved.and_then(|moved| keys.iter().position(|key| key == moved));
    Ok((keys, moved))
}

// The place in a tree that a record moves to, by route keys: under `parent`, or at the top for none, and before
// `before` there, or after them all for none.
#[derive(Debug)]
struct Move {
    key: String,
    parent: Option<String>,
    before: Option<String>,
    version: ExpectedVersion,
}

impl Move {
    async fn sent(mut input: Map<String, Value>) -> laravel::Result<Self> {
        Rules::new()
            .field("key", [Rule::required(), Rule::string()])
            .field("parent", [Rule::present(), Rule::string()])
            .nullable("parent")
            .field("before", [Rule::present(), Rule::string()])
            .nullable("before")
            .field("version", [Rule::string()])
            .nullable("version")
            .validate(&input)
            .await?;
        let mut text = |name: &str| match input.remove(name) {
            Some(Value::String(text)) => Some(text),
            _ => None,
        };
        let key = text("key").unwrap_or_default();
        Ok(Self {
            parent: text("parent"),
            before: text("before"),
            version: text("version").map_or(ExpectedVersion::Missing, |version| {
                ExpectedVersion::named(&version, &key)
            }),
            key,
        })
    }
}

// A key outside the viewer's scope, or in the trash, reads as a key that no record has.
async fn placed(engine: &dyn ResourceEngine, key: &str) -> laravel::Result<ErasedRecord<'static>> {
    let record = engine.source().find(key, true).await?;
    let record = record.ok_or_else(|| laravel::abort(404))?;
    if engine.query()?.model().is_trashed(&record)? {
        return Err(laravel::abort(404));
    }
    Ok(record)
}

impl<U: PanelUser> DeclaredResource<'_, U> {
    pub(super) fn put_in_order<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        related: Related<'a, U>,
    ) -> BoxFuture<'a, Reordering> {
        Box::pin(async move {
            if self.related_resource().is_some() || !self.table().is_reorderable() {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(self.slug(), "reorder");
            trace.authorize(self.reorder_access(user)).await?.authorize()?;
            let table = table_for(self.table(), Some(user)).await?;
            if table.is_read_only() {
                return Err(laravel::abort(403));
            }
            let Some(order) = table.reorder_column() else {
                return Err(laravel::abort(404));
            };
            let engine = self.engine(Some(user));
            let engine = &*engine;
            let connection = engine.query()?.model().connection()?;
            let Some(tree) = table.shown_tree() else {
                let (keys, moved) = sent_keys(input, table.selection_limit()).await?;
                return transaction_on(&connection, self.reorder_all(user, engine, order, keys, moved)).await;
            };
            let place = Move::sent(input).await?;
            let place = &place;
            let moved = connection
                .transaction_with_attempts(3, async |_| {
                    self.move_in_tree(user, engine, order, tree, place, related).await
                })
                .await;
            match moved {
                // A listener that waited for the commit failed, and the move is saved.
                Err(error) if error.is::<AfterCommitError>() => {
                    laravel::report(error);
                    Ok(Reordering::Reordered)
                }
                moved => moved,
            }
        })
    }

    fn reorder_all<'a>(
        &'a self,
        user: &'a U,
        engine: &'a dyn ResourceEngine,
        order: ReorderColumn,
        keys: Vec<String>,
        moved: Option<usize>,
    ) -> BoxFuture<'a, Reordering> {
        Box::pin(async move {
            let trace = Trace::new(self.slug(), "reorder");
            let source = engine.query()?;
            let model = source.model();
            let matching = source
                .scoped()
                .filter_some(model.deletion_time().map(|deleted_at| deleted_at.is_null()));
            let wanted = model.parse_route_keys(&keys);
            // A key outside the scope reads as a key that no record has.
            if wanted.len() != keys.len() {
                return Err(laravel::abort(404));
            }
            let found = matching
                .clone()
                .filter(model.route_key_column().is_in(wanted))
                .lock_for_update();
            let found = trace.query(found.get()).await?;
            if found.len() != keys.len() {
                return Err(laravel::abort(404));
            }
            // Every record of the scope takes a place, so that no two share one.
            if trace.query(matching.count()).await? != keys.len() as u64 {
                return Ok(Reordering::Changed);
            }
            let mut found = found
                .into_owned(self.slug())
                .into_iter()
                .map(|record| Ok((model.record().route_key_of(&record)?, record)))
                .collect::<laravel::Result<HashMap<String, ErasedRecord<'static>>>>()?;
            let records = keys
                .iter()
                .map(|key| found.remove(key).ok_or_else(|| laravel::abort(404)))
                .collect::<laravel::Result<Vec<_>>>()?;
            self.typed.arrange(self, user, records, order, moved).await?;
            Ok(Reordering::Reordered)
        })
    }

    fn move_in_tree<'a>(
        &'a self,
        user: &'a U,
        engine: &'a dyn ResourceEngine,
        order: ReorderColumn,
        tree: Tree,
        place: &'a Move,
        related: Related<'a, U>,
    ) -> BoxFuture<'a, Reordering> {
        Box::pin(async move {
            let trace = Trace::new(self.slug(), "reorder");
            let source = engine.query()?;
            let model = source.model();
            let facts = model.record();
            let mut record = trace.query(placed(engine, &place.key)).await?;
            let parent = match &place.parent {
                Some(key) => facts.key_of(&trace.query(placed(engine, key)).await?)?,
                None => Value::Null,
            };
            let before = match &place.before {
                Some(key) => Some(facts.key_of(&trace.query(placed(engine, key)).await?)?),
                None => None,
            };
            let direction = if order.direction.is_descending() {
                Direction::Desc
            } else {
                Direction::Asc
            };
            let most = self.table().selection_limit();
            let siblings = beside(source, Some(tree.parent), &parent)
                .order_by(model.column(order.column).order(direction))
                .order_by(model.key_column().order(direction))
                .limit(most.saturating_add(1))
                .lock_for_update();
            let moved = facts.key_of(&record)?;
            let mut others = Vec::new();
            let mut at = None;
            for sibling in trace.query(siblings.get()).await?.into_owned(self.slug()) {
                let key = facts.key_of(&sibling)?;
                if key == moved {
                    continue;
                }
                if before.as_ref() == Some(&key) {
                    at = Some(others.len());
                }
                others.push(sibling);
            }
            // More than the list shows as a tree.
            if others.len() as u64 >= most {
                return Ok(Reordering::Changed);
            }
            let at = match (&before, at) {
                (None, _) => others.len(),
                (Some(_), Some(at)) => at,
                (Some(_), None) => return Ok(Reordering::Changed),
            };
            if facts.attribute(&record, tree.parent)? != parent {
                if !parent.is_null() && !tree_takes(engine, tree, Some(&place.key), &parent).await? {
                    return Ok(Reordering::Changed);
                }
                // A cell's write leaves out a field that the user may not write, and says nothing.
                if self.field_access(user).await?.is_locked(tree.parent) {
                    return Err(laravel::abort(403));
                }
                let values = Map::from_iter([(tree.parent.to_owned(), parent)]);
                let write = Write::new(WriteKind::Cell(tree.parent.to_owned()), values, place.version.clone());
                let writer = Writing::new(user, related);
                record = match update_record(engine, &writer, &place.key, write).await? {
                    Update::Saved(saved) => placed(engine, &saved.key).await?,
                    Update::Conflict(_) => return Ok(Reordering::Stale),
                };
            }
            others.insert(at, record);
            self.typed.arrange(self, user, others, order, Some(at)).await?;
            Ok(Reordering::Reordered)
        })
    }
}

#[cfg(test)]
mod tests {
    use laravel::http::StatusCode;
    use serde_json::json;

    use super::*;

    fn body(value: Value) -> Map<String, Value> {
        serde_json::from_value(value).unwrap()
    }

    #[tokio::test]
    async fn a_reorder_takes_each_key_once_up_to_the_selection() {
        let keys = sent_keys(body(json!({ "keys": ["news", "events"] })), 1000).await;
        assert_eq!(keys.unwrap(), (vec!["news".to_owned(), "events".to_owned()], None));
        for (key, moved) in [("events", Some(1)), ("opinion", None)] {
            let sent = sent_keys(body(json!({ "keys": ["news", "events"], "key": key })), 1000).await;
            assert_eq!(sent.unwrap().1, moved, "{key}");
        }
        for (sent, limit) in [
            (json!({}), 1000),
            (json!({ "keys": [] }), 1000),
            (json!({ "keys": [1] }), 1000),
            (json!({ "keys": ["news", "news"] }), 1000),
            (json!({ "keys": ["a", "b", "c"] }), 2),
        ] {
            let error = sent_keys(body(sent.clone()), limit).await.unwrap_err();
            assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY, "{sent}");
        }
    }

    #[tokio::test]
    async fn a_move_names_its_parent_and_the_record_after_it_or_null() {
        let place = Move::sent(body(json!({ "key": "opinion", "parent": "news", "before": null })));
        let place = place.await.unwrap();
        assert_eq!(
            (place.key.as_str(), place.parent.as_deref(), place.before, place.version),
            ("opinion", Some("news"), None, ExpectedVersion::Missing)
        );
        let over_any = json!({ "key": "opinion", "parent": "news", "before": null, "version": "*" });
        assert_eq!(Move::sent(body(over_any)).await.unwrap().version, ExpectedVersion::Any);
        for sent in [
            json!({ "keys": ["news"] }),
            json!({ "key": "opinion", "before": null }),
            json!({ "key": "opinion", "parent": null }),
            json!({ "key": 1, "parent": null, "before": null }),
            json!({ "key": "opinion", "parent": ["news"], "before": null }),
            json!({ "key": "opinion", "parent": null, "before": null, "version": 3 }),
        ] {
            let error = Move::sent(body(sent.clone())).await.unwrap_err();
            assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY, "{sent}");
        }
    }
}
