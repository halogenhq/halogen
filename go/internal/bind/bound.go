package bind

import (
	"slices"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/schema"
)

// Form is a resource's form once its fields are resolved: the schema it
// sends and the inputs it writes.
type Form struct {
	Schema schema.Form
	Inputs []Input
}

// Input is a form field that writes its column from the request's value
// under the column's name.
type Input struct {
	Field Field
	// Label is the field's label, which the validation messages name it by.
	Label string
	// Rules are the field's validation rules, which run on the value that the
	// request sends for it.
	Rules []validation.Rule
	// RequiredOn lists the operations on which the field also requires a
	// value.
	RequiredOn []schema.Operation
	// Unwritten lists the operations on which the field is hidden or
	// disabled, so that a request never writes it there, whatever value it
	// carries.
	Unwritten []schema.Operation
}

// Writes reports whether the input writes its column on operation.
func (i Input) Writes(operation schema.Operation) bool {
	return !slices.Contains(i.Unwritten, operation)
}

// RulesOn returns the input's validation rules on operation.
func (i Input) RulesOn(operation schema.Operation) []validation.Rule {
	if slices.Contains(i.RequiredOn, operation) {
		return append([]validation.Rule{rule.Required}, i.Rules...)
	}

	return i.Rules
}

// Table is a resource's table once its columns are resolved: the schema it
// sends and the columns that its query string may sort and search.
type Table struct {
	Schema schema.Table
	// Sortable are the columns that ?sort= may name.
	Sortable []string
	// Searchable are the columns that ?search= looks in.
	Searchable []string
	// PageSizes are the page sizes that ?per_page= may ask for, the first
	// being the default.
	PageSizes []int
}
