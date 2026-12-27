package parity

import (
	"context"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

var panels = halogen.For[staff]()

type (
	Resource[M any] = halogen.Resource[M, staff]
	Policy[M any]   = halogen.Policy[M, staff]
)

// Each builds the builder's part of the cases of a file of conformance/corpus, by its path.
var declarations = conformance.Declarations{
	"v1/resource-names.json":    resourceNames,
	"v1/record-navigation.json": recordNavigation,
	"v1/open-to-ai.json":        openToAI,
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

type stage string

const (
	stageDraft stage = "draft"
	stageReady stage = "ready"
)

func (s stage) Label() string {
	if s == stageReady {
		return "Ready"
	}

	return "Draft"
}

type post struct {
	DeletedAt   *time.Time        `json:"deleted_at"`
	Position    int64             `json:"position"`
	ID          int64             `json:"id"`
	Title       string            `json:"title"`
	Slug        string            `json:"slug"`
	Excerpt     *string           `json:"excerpt"`
	Content     *string           `json:"content"`
	Status      string            `json:"status"`
	Stage       stage             `json:"stage"`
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
	ParentID    *int64            `json:"parent_id"`
	Parent      *post             `json:"parent,omitzero" model:"belongs_to"`
	Comments    []comment         `json:"comments,omitzero" model:"has_many"`
	// The aggregates of the author that the tables' relationship columns
	// show, where Laravel Go loads them.
	AuthorCount  *int64 `json:"author_count,omitzero" model:"count"`
	AuthorSumID  *int64 `json:"author_sum_id,omitzero" model:"sum=author.id"`
	AuthorExists *bool  `json:"author_exists,omitzero" model:"exists=author"`
	// The last comment's date, which a column of a maximum shows.
	CommentsMaxCreatedAt *time.Time `json:"comments_max_created_at,omitzero" model:"max=comments.created_at"`
}

type comment struct {
	ID        int64     `json:"id"`
	PostID    int64     `json:"post_id"`
	CreatedAt time.Time `json:"created_at"`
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

// A resource refuses to boot without a complete policy.
func allowAll[M any]() Policy[M] {
	everyone := func() auth.Ability[staff] { return func(context.Context, *staff) error { return nil } }
	each := func(*M) auth.Ability[staff] { return everyone() }

	return Policy[M]{ViewAny: everyone, Create: everyone, Update: each, Delete: each}
}

func schemaOf(t testing.TB, resource halogen.PanelResource[staff]) schema.Resource {
	t.Helper()

	return halogentest.ResourceSchema(t, laraveltest.New(t, laravel.Options{}).Context(), resource)
}

func httpLogEntries() *halogen.Resource[HTTPLogEntry, staff] {
	return panels.NewResource[HTTPLogEntry]().
		Policy(allowAll[HTTPLogEntry]()).
		Table(func(p *HTTPLogEntry) *table.Table {
			return table.New(table.NewTextColumn(&p.Path))
		}).
		RecordActions().
		ToolbarActions().
		WithoutStickyFormActions()
}

// Its slug and labels derive from its model's name by the contract's naming rule.
func resourceNames(t testing.TB) []conformance.Parts {
	return []conformance.Parts{{Resource: new(schemaOf(t, httpLogEntries()))}}
}

func recordNavigation(t testing.TB) []conformance.Parts {
	return []conformance.Parts{{Resource: new(schemaOf(t, httpLogEntries().WithoutRecordNavigation()))}}
}

func openToAI(t testing.TB) []conformance.Parts {
	return []conformance.Parts{{Resource: new(schemaOf(t, httpLogEntries().AI(func(*HTTPLogEntry) *ai.Access { return ai.NewReadAccess() })))}}
}
