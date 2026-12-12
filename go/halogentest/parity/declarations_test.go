package parity

import (
	"context"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// declarations are Go's implementations of the declarations of
// conformance/parity/cases.json, by their IDs: each builds the cases of its
// corpus file with Go's builders.
var declarations = halogentest.Declarations{
	"resources/resource-names": resourceNames,
}

// The models of the declarations, with the fields their builders name.

type staff struct {
	ID       int64   `json:"id"`
	Name     string  `json:"name"`
	Email    string  `json:"email"`
	Phone    *string `json:"phone"`
	Website  *string `json:"website"`
	Password string  `json:"password"`
}

// post is a story of the magazine, which the forms' and the tables'
// declarations build on.
type post struct {
	DeletedAt   *time.Time        `json:"deleted_at"`
	Position    int64             `json:"position"`
	ID          int64             `json:"id"`
	Title       string            `json:"title"`
	Slug        string            `json:"slug"`
	Excerpt     *string           `json:"excerpt"`
	Content     *string           `json:"content"`
	Status      string            `json:"status"`
	Published   bool              `json:"published"`
	Featured    bool              `json:"featured"`
	Sponsored   bool              `json:"sponsored"`
	PublishedAt *time.Time        `json:"published_at"`
	CreatedAt   time.Time         `json:"created_at"`
	EmbargoOn   *date.Date        `json:"embargo_on"`
	ReadingTime *int32            `json:"reading_time"`
	Fee         *float64          `json:"fee"`
	Tags        db.JSON[[]string] `json:"tags"`
	Keywords    *string           `json:"keywords"`
	Category    *string           `json:"category"`
	AuthorID    int64             `json:"author_id"`
	Author      *staff            `json:"author,omitzero" model:"belongs_to"`
	// The aggregates of the author that the tables' relationship columns
	// show, where Laravel for Go loads them.
	AuthorCount  *int64 `json:"author_count,omitzero" model:"count"`
	AuthorSumID  *int64 `json:"author_sum_id,omitzero" model:"sum=author.id"`
	AuthorExists *bool  `json:"author_exists,omitzero" model:"exists=author"`
}

func (s staff) AuthIdentifier() string    { return "" }
func (s staff) AuthPassword() string      { return s.Password }
func (s staff) AuthRememberToken() string { return "" }

var _ auth.Authenticatable = staff{}

// HTTPLogEntry is a model whose name has several words and an acronym, as
// Go spells it.
type HTTPLogEntry struct {
	ID   int64  `json:"id"`
	Path string `json:"path"`
}

// allowAll is the policy of a case's resource, which lets every user do
// everything, since a resource refuses to boot without a complete policy.
func allowAll[M any]() halogen.Policy[M, staff] {
	everyone := func() auth.Ability[staff] { return func(context.Context, *staff) error { return nil } }
	each := func(*M) auth.Ability[staff] { return everyone() }

	return halogen.Policy[M, staff]{ViewAny: everyone, Create: everyone, Update: each, Delete: each}
}

// resourceNames is a resource whose slug and labels derive from its model's
// name by the contract's naming rule, with no actions.
func resourceNames(t testing.TB) []any {
	resource := halogen.NewResource[HTTPLogEntry, staff]().
		Policy(allowAll[HTTPLogEntry]()).
		Table(func(p *HTTPLogEntry) *table.Table {
			return table.New(table.NewTextColumn(&p.Path))
		}).
		RecordActions().
		ToolbarActions().
		WithoutStickyFormActions()
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}

	return []any{map[string]any{
		"name":     "the empty list of a resource named by the contract's rule",
		"resource": declared(t, resource),
		"records":  []any{},
		"expect": []any{map[string]any{"text": map[string]any{
			"message": "table.empty_state.heading",
			"replace": map[string]any{"label": "http log entries"},
		}}},
	}}
}

// declared returns resource's schema, as a user with no field hidden from
// them sees it.
func declared(t testing.TB, resource halogen.ResourceSchema) schema.Resource {
	t.Helper()
	declared, err := resource.Declared(t.Context())
	if err != nil {
		t.Fatal(err)
	}

	return declared
}
