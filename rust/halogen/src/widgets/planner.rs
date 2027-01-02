use std::any::TypeId;

use laravel::model::Model;

use super::table::{ModelQueryOf, TableWidget, WidgetLayout};
use super::widget::{Data, DataKind, WidgetContent, sealed};
use crate::ModelResource;
use crate::schema::props::PlannerView;
use crate::schema::{ColumnSpan, Responsive};
use crate::table::FilterValue;

/// A widget of the planner of the resource `R`, which its table offers with
/// [`Table::planner`](crate::table::Table::planner), over the records of `R`'s query scope for the
/// user, whom `R`'s policy must let list them. A click on a record opens its page.
///
/// The planner keeps its date and its view in the page's query string under the widget's name, as
/// `rota[date]=2027-01-04`.
///
/// ```ignore
/// impl Widget for Rota {
///     type User = User;
///     type Filters = ();
///     type Content = PlannerWidget<VisitResource>;
///
///     async fn content(_: &Context<'_, Self>) -> laravel::Result<PlannerWidget<VisitResource>> {
///         Ok(PlannerWidget::new().view(PlannerView::Week))
///     }
/// }
/// ```
#[derive(Debug)]
pub struct PlannerWidget<R> {
    table: TableWidget<R>,
    view: Option<PlannerView>,
}

impl<R: ModelResource> PlannerWidget<R> {
    /// A widget of the planner of the resource's records.
    pub fn new() -> Self {
        Self {
            table: TableWidget::new(),
            view: None,
        }
    }

    /// Opens the planner on `view`, in place of its default view.
    pub fn view(mut self, view: PlannerView) -> Self {
        self.view = Some(view);
        self
    }

    /// Narrows the records as [`TableWidget::scope`] does.
    pub fn scope(mut self, scope: impl Fn(ModelQueryOf<R>) -> ModelQueryOf<R> + Send + Sync + 'static) -> Self
    where
        R::Model: Model,
    {
        self.table = self.table.scope(scope);
        self
    }

    /// Sets one of the table's filters as [`TableWidget::filter`] does.
    pub fn filter(mut self, name: &str, value: impl Into<FilterValue>) -> Self {
        self.table = self.table.filter(name, value);
        self
    }
}

impl<R: ModelResource> Default for PlannerWidget<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R> sealed::Sealed for PlannerWidget<R> {}

impl<R: ModelResource> WidgetContent for PlannerWidget<R> {
    const COMPONENT: &'static str = "PlannerWidget";
    const WHEN_VISIBLE: bool = true;

    fn model() -> Option<TypeId> {
        Some(TypeId::of::<R::Model>())
    }

    /// Every column, as a planner needs the width.
    fn column_span() -> Responsive<ColumnSpan> {
        Responsive::all(ColumnSpan::Full)
    }

    fn into_data(self) -> laravel::Result<Data> {
        Ok(Data(DataKind::Table(
            self.table.into_defaults().laid_out(WidgetLayout::Planner(self.view)),
        )))
    }
}
