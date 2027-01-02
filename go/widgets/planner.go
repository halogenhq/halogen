package widgets

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// PlannerWidget is the planner of the records of the model M's resource in the
// panel, which its table offers with Planner, over the records that the
// resource lets the user reach. It shows only to a user whom the resource's
// policy lets list them, across the grid's width, and a click on a record
// opens its page:
//
//	func (Rota) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.PlannerWidget[models.Visit], error) {
//		return widgets.NewPlannerWidget[models.Visit]().View(schema.PlannerViewWeek), nil
//	}
//
// The planner keeps its date and its view in the page's query string under
// the widget's name, as rota[date]=2026-12-24.
type PlannerWidget[M any] struct {
	table *TableWidget[M]
}

// NewPlannerWidget returns a widget of the planner of M's resource.
func NewPlannerWidget[M any]() *PlannerWidget[M] {
	return &PlannerWidget[M]{table: NewTableWidget[M]()}
}

// View opens the planner on view, in place of its default view.
func (p *PlannerWidget[M]) View(view schema.PlannerView) *PlannerWidget[M] {
	p.table.defaults.View = string(view)

	return p
}

// Scope narrows the records as [TableWidget.Scope] does.
func (p *PlannerWidget[M]) Scope(scope func(query *model.Builder[M]) *model.Builder[M]) *PlannerWidget[M] {
	p.table.Scope(scope)

	return p
}

// Filter sets one of the table's filters as [TableWidget.Filter] does.
func (p *PlannerWidget[M]) Filter(name string, value any) *PlannerWidget[M] {
	p.table.Filter(name, value)

	return p
}

func (*PlannerWidget[M]) component() string { return "PlannerWidget" }

func (*PlannerWidget[M]) whenVisible() bool { return true }

func (*PlannerWidget[M]) model() reflect.Type { return reflect.TypeFor[M]() }

func (*PlannerWidget[M]) columnSpan() schema.Responsive[schema.ColumnSpan] {
	return schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}
}

func (p *PlannerWidget[M]) data(ctx context.Context, run bind.WidgetRun) (any, error) {
	if err := errors.Join(p.table.problems...); err != nil {
		return nil, fmt.Errorf("the planner widget of %s: %w", reflect.TypeFor[M]().Name(), err)
	}
	p.table.defaults.Layout = schema.ListLayoutPlanner

	return p.table.data(ctx, run)
}
