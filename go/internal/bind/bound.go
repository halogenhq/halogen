package bind

import (
	"context"
	"encoding/json/jsontext"
	"reflect"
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
	// RequiredOn lists the operations on which the field requires a value.
	RequiredOn []schema.Operation
	// Unwritten lists the operations on which the field is hidden or
	// disabled, so that a request never writes it there, whatever value it
	// carries.
	Unwritten []schema.Operation
	// Conditions are the expressions over the form's values that hide,
	// disable or require the field, which the server evaluates on the
	// submitted values as the browser does.
	Conditions Conditions
	// Default is the value that the create page starts with, as JSON, which
	// a create also writes when the request leaves the field out, if any.
	Default jsontext.Value
	// Unique is whether no other record of the model may hold the value,
	// which the resource checks against its table, leaving out the record
	// that it updates.
	Unique bool
	// FillOnCreate, when set, gives the value that a create writes, whatever
	// the request sends, for the user on ctx.
	FillOnCreate func(ctx context.Context) (any, error)
	// Related is the model whose records a relationship select chooses, or
	// nil.
	Related reflect.Type
	// Exists is a relationship select's rule that its value is a record of
	// the related model, which the resource checks when the panel has no
	// resource of that model, whose scope it checks otherwise.
	Exists validation.Rule
	// Options, when set, finds the options of a select that loads them from
	// the field-options endpoint.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// OptionLabels, when set, finds the labels of the options that a
	// record's value chooses, which the edit and view pages preload.
	OptionLabels func(ctx context.Context, values []string) ([]schema.SelectOption, error)
	// Wire, when set, is the type that the request's value binds to in
	// place of the column's, such as the list of tags that a text column
	// stores joined.
	Wire reflect.Type
	// Dehydrate, when set, sets column, the field of the record, from wire,
	// the request's value bound to Wire.
	Dehydrate func(wire, column reflect.Value) error
	// Format, when set, turns the column's value, as the record's JSON
	// writes it, into the value that the form starts with.
	Format func(stored jsontext.Value) (jsontext.Value, error)
	// Link, when set, makes the field write a belongs-to-many relationship's
	// join rows in place of a column.
	Link *Link
}

// Link is a belongs-to-many relationship whose related records a field
// chooses by their keys, which the request sends as text.
type Link struct {
	// Relation is the relationship's name, which the record loads and syncs.
	Relation string
	// Keys converts the keys that the request sends to the related model's
	// key type.
	Keys func(keys []string) ([]any, error)
}

// WireType returns the type that the request's value binds to.
func (i Input) WireType() reflect.Type {
	if i.Wire != nil {
		return i.Wire
	}

	return i.Field.Type
}

// Writes reports whether the input writes its column on operation.
func (i Input) Writes(operation schema.Operation) bool {
	return !slices.Contains(i.Unwritten, operation)
}

// RulesOn returns the input's validation rules on operation, starting with
// the required rule when the field requires a value there.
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
	// Filters are the filters that ?filter[name]= sets.
	Filters []Filter
	// Cursor is whether the list pages by cursor, ?cursor=, rather than by
	// page number.
	Cursor bool
	// Counts are the columns that count each record's related records, by
	// their names, each with the relationship that it counts, which the list
	// loads and sorts by.
	Counts map[string]string
	// Tabs are the tabs that ?tab= chooses, the first being the default.
	Tabs []Tab
}
