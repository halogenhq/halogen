package bind

import (
	"context"
	"reflect"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// CellRelationship reads a page of choices or the labels of a page's keys within the related resource's scope.
type CellRelationship struct {
	Model  reflect.Type
	Title  string
	Page   func(context.Context, rows.Rows, string, pagination.Page) (*pagination.Paginator[schema.SelectOption], error)
	Labels func(context.Context, rows.Rows, []string) ([]schema.SelectOption, error)
}
