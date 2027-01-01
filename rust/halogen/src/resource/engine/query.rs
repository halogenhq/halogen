use std::any::{Any, type_name};
use std::fmt;

use laravel::db::{self, Builder, Condition, Expr, Order, Source, Values};
use laravel::model::Model;
use laravel::pagination::{CursorPaginator, Paginator, SimplePaginator};

use super::records::Records;
use crate::resource::{BoxFuture, ErasedRecord};

/// A query of a resource's model, with its type erased, which
/// [`ResourceAuthorization::scope`](crate::resource::ResourceAuthorization::scope) narrows to the resource's
/// query scope.
pub struct ModelQuery(Box<dyn RecordQuery>);

/// A query as the closures of a declaration take and return it.
pub(crate) type AnyQuery = Box<dyn Any + Send>;

enum Clause {
    Filter(Condition),
    OrderBy(Order),
    LeftJoin(Source, Condition),
    Limit(u64),
    Offset(u64),
    Unordered,
    LockForUpdate,
}

trait RecordQuery: Send + Sync {
    fn type_name(&self) -> &'static str;

    fn into_any(self: Box<Self>) -> AnyQuery;

    fn duplicate(&self) -> Box<dyn RecordQuery>;

    fn with(self: Box<Self>, clause: Clause) -> Box<dyn RecordQuery>;

    fn through(self: Box<Self>, change: &dyn Fn(AnyQuery) -> Option<AnyQuery>) -> Option<Box<dyn RecordQuery>>;

    fn select_column(self: Box<Self>, column: Expr) -> Builder;

    fn into_source(self: Box<Self>, alias: &str) -> Source;

    fn count(&self) -> BoxFuture<'static, u64>;

    fn move_up(&self, column: &str, by: i64) -> BoxFuture<'static, u64>;

    fn get(&self) -> BoxFuture<'static, Records>;

    fn first(&self, resource: &str) -> BoxFuture<'static, Option<ErasedRecord<'static>>>;

    fn keys(&self) -> BoxFuture<'static, Vec<Expr>>;

    fn page(&self, per_page: u64, page: u64) -> BoxFuture<'static, (Records, Paginator<()>)>;

    fn simple_page(&self, per_page: u64, page: u64) -> BoxFuture<'static, (Records, SimplePaginator<()>)>;

    fn cursor_page(&self, per_page: u64, cursor: String) -> BoxFuture<'static, (Records, CursorPaginator<()>)>;
}

impl<M: Model> RecordQuery for Builder<M> {
    fn type_name(&self) -> &'static str {
        type_name::<Self>()
    }

    fn into_any(self: Box<Self>) -> AnyQuery {
        self
    }

    fn duplicate(&self) -> Box<dyn RecordQuery> {
        Box::new(self.clone())
    }

    fn with(mut self: Box<Self>, clause: Clause) -> Box<dyn RecordQuery> {
        let query = *self;
        *self = match clause {
            Clause::Filter(condition) => query.filter(condition),
            Clause::OrderBy(order) => query.order_by(order),
            Clause::LeftJoin(source, on) => query.left_join(source, on),
            Clause::Limit(limit) => query.limit(limit),
            Clause::Offset(offset) => query.offset(offset),
            Clause::Unordered => query.unordered(),
            Clause::LockForUpdate => query.lock_for_update(),
        };
        self
    }

    fn through(self: Box<Self>, change: &dyn Fn(AnyQuery) -> Option<AnyQuery>) -> Option<Box<dyn RecordQuery>> {
        let changed: Box<Self> = change(self)?.downcast().ok()?;
        Some(changed)
    }

    fn select_column(self: Box<Self>, column: Expr) -> Builder {
        Builder::select_column(*self, column)
    }

    fn into_source(self: Box<Self>, alias: &str) -> Source {
        db::sub(*self, alias)
    }

    fn count(&self) -> BoxFuture<'static, u64> {
        Box::pin(Self::count(self))
    }

    fn move_up(&self, column: &str, by: i64) -> BoxFuture<'static, u64> {
        Box::pin(self.update_values(Values::new().set(column, db::col(column) + by)))
    }

    fn get(&self) -> BoxFuture<'static, Records> {
        let records = Self::get(self);
        Box::pin(async move { Ok(Records::new(records.await?)) })
    }

    fn first(&self, resource: &str) -> BoxFuture<'static, Option<ErasedRecord<'static>>> {
        let (record, resource) = (Self::first(self), resource.to_owned());
        Box::pin(async move { Ok(record.await?.map(|record| ErasedRecord::owned(resource, record))) })
    }

    fn keys(&self) -> BoxFuture<'static, Vec<Expr>> {
        let keys = self.pluck(M::META.key);
        Box::pin(async move { Ok(keys.await?.into_iter().map(db::expr).collect()) })
    }

    fn page(&self, per_page: u64, page: u64) -> BoxFuture<'static, (Records, Paginator<()>)> {
        let page = self.paginate(per_page).page(page);
        Box::pin(async move {
            let mut records = Vec::new();
            let page = page.await?.map(|record| records.push(record));
            Ok((Records::new(records), page))
        })
    }

    fn simple_page(&self, per_page: u64, page: u64) -> BoxFuture<'static, (Records, SimplePaginator<()>)> {
        let page = self.simple_paginate(per_page).page(page);
        Box::pin(async move {
            let mut records = Vec::new();
            let page = page.await?.map(|record| records.push(record));
            Ok((Records::new(records), page))
        })
    }

    fn cursor_page(&self, per_page: u64, cursor: String) -> BoxFuture<'static, (Records, CursorPaginator<()>)> {
        let page = self.cursor_paginate(per_page).cursor(cursor);
        Box::pin(async move {
            let mut records = Vec::new();
            let page = page.await?.map(|record| records.push(record));
            Ok((Records::new(records), page))
        })
    }
}

impl ModelQuery {
    /// The query `query`.
    pub fn new<M: Model>(query: Builder<M>) -> Self {
        Self(Box::new(query))
    }

    /// The query, as a query of `M`.
    ///
    /// # Panics
    ///
    /// When it is a query of another model. The panel checks at boot that a manager's related model is
    /// its related resource's, which only scopes queries of its own model.
    pub fn downcast<M: Model>(self) -> Builder<M> {
        let given = self.type_name();
        match self.0.into_any().downcast() {
            Ok(query) => *query,
            Err(_) => panic!("a `{given}` was read as a `{}`", type_name::<Builder<M>>()),
        }
    }

    pub(crate) fn type_name(&self) -> &'static str {
        self.0.type_name()
    }

    // `None` when `change` takes or returns another query.
    pub(crate) fn through(self, change: &dyn Fn(AnyQuery) -> Option<AnyQuery>) -> Option<Self> {
        self.0.through(change).map(Self)
    }

    pub(crate) fn filter(self, condition: Condition) -> Self {
        Self(self.0.with(Clause::Filter(condition)))
    }

    pub(crate) fn filter_some(self, condition: Option<Condition>) -> Self {
        match condition {
            Some(condition) => self.filter(condition),
            None => self,
        }
    }

    pub(crate) fn order_by(self, order: Order) -> Self {
        Self(self.0.with(Clause::OrderBy(order)))
    }

    pub(crate) fn left_join(self, source: Source, on: Condition) -> Self {
        Self(self.0.with(Clause::LeftJoin(source, on)))
    }

    pub(crate) fn limit(self, limit: u64) -> Self {
        Self(self.0.with(Clause::Limit(limit)))
    }

    pub(crate) fn offset(self, offset: u64) -> Self {
        Self(self.0.with(Clause::Offset(offset)))
    }

    pub(crate) fn unordered(self) -> Self {
        Self(self.0.with(Clause::Unordered))
    }

    pub(crate) fn lock_for_update(self) -> Self {
        Self(self.0.with(Clause::LockForUpdate))
    }

    pub(crate) fn select_column(self, column: Expr) -> Builder {
        self.0.select_column(column)
    }

    pub(crate) fn into_source(self, alias: &str) -> Source {
        self.0.into_source(alias)
    }

    pub(crate) fn count(&self) -> BoxFuture<'static, u64> {
        self.0.count()
    }

    /// Adds `by` to `column` in every record of the query.
    pub(crate) fn move_up(&self, column: &str, by: i64) -> BoxFuture<'static, u64> {
        self.0.move_up(column, by)
    }

    pub(crate) fn get(&self) -> BoxFuture<'static, Records> {
        self.0.get()
    }

    pub(crate) fn first(&self, resource: &str) -> BoxFuture<'static, Option<ErasedRecord<'static>>> {
        self.0.first(resource)
    }

    // The records' keys.
    pub(crate) fn keys(&self) -> BoxFuture<'static, Vec<Expr>> {
        self.0.keys()
    }

    // With their total.
    pub(crate) fn page(&self, per_page: u64, page: u64) -> BoxFuture<'static, (Records, Paginator<()>)> {
        self.0.page(per_page, page)
    }

    // The table's own page, never the request's, which another table on the page may own.
    pub(crate) fn simple_page(
        &self,
        per_page: u64,
        page: Option<u64>,
    ) -> BoxFuture<'static, (Records, SimplePaginator<()>)> {
        self.0.simple_page(per_page, page.unwrap_or(1))
    }

    // Text that isn't a cursor, as no text is, reads as the first page.
    pub(crate) fn cursor_page(
        &self,
        per_page: u64,
        cursor: Option<String>,
    ) -> BoxFuture<'static, (Records, CursorPaginator<()>)> {
        self.0.cursor_page(per_page, cursor.unwrap_or_default())
    }
}

impl Clone for ModelQuery {
    fn clone(&self) -> Self {
        Self(self.0.duplicate())
    }
}

impl fmt::Debug for ModelQuery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ModelQuery").field(&self.type_name()).finish()
    }
}
