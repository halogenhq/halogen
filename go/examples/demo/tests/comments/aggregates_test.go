package comments

import (
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

// A list without projection or a manager must still keep trashed comments out of every aggregate.
type thread struct {
	model.Model

	ID                   int64            `json:"id"`
	PublicationID        int64            `json:"publication_id"`
	Comments             []models.Comment `json:"comments,omitzero" model:"has_many,foreign_key=post_id"`
	CommentsCount        *int64           `json:"comments_count,omitzero" model:"count"`
	CommentsExists       *bool            `json:"comments_exists,omitzero" model:"exists=comments"`
	CommentsSumID        *int64           `json:"comments_sum_id,omitzero" model:"sum=comments.id"`
	CommentsAvgID        *float64         `json:"comments_avg_id,omitzero" model:"avg=comments.id"`
	CommentsMaxID        *int64           `json:"comments_max_id,omitzero" model:"max=comments.id"`
	CommentsMinID        *int64           `json:"comments_min_id,omitzero" model:"min=comments.id"`
	CommentsMaxCreatedAt *time.Time       `json:"comments_max_created_at,omitzero" model:"max=comments.created_at"`
}

func (thread) TableName() string { return "posts" }

func TestTrashAppliesToAggregatesAndCountOrderWithoutAManager(t *testing.T) {
	each := func(*thread) auth.Ability[models.User] { return policies.ViewAnyPosts() }
	posts := panels.NewResource[thread]().WithoutCreatePage().WithoutProjection().
		TenantOwnershipRelationship(func(p *thread) *int64 { return &p.PublicationID }).
		Policy(Policy[thread]{ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, Update: each, Delete: each}).
		Table(func(p *thread) *table.Table {
			return table.New(
				table.NewCountTextColumn(&p.Comments).Sortable(),
				table.NewExistsTextColumn(&p.Comments),
				table.NewSumTextColumn(&p.Comments, func(c *models.Comment) *int64 { return &c.ID }),
				table.NewAvgTextColumn(&p.Comments, func(c *models.Comment) *int64 { return &c.ID }),
				table.NewMaxTextColumn(&p.Comments, func(c *models.Comment) *int64 { return &c.ID }),
				table.NewMinTextColumn(&p.Comments, func(c *models.Comment) *int64 { return &c.ID }),
				table.NewMaxTextColumn(&p.Comments, func(c *models.Comment) *time.Time { return &c.CreatedAt }).DateTime(),
			).Paginated(100)
		})
	// The fixture's posts are threads, so no resource of the panel owns the
	// comments' posts: the comments' trash, which the threads' aggregates
	// leave out, needs no tenant scope of its own.
	comments := panels.NewResource[models.Comment]().WithoutCreatePage().WithoutTenantScope().
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		Policy(Policy[models.Comment]{
			ViewAny: policies.ViewAnyComments, Create: policies.CreateComment, Update: policies.ModerateComment, Delete: policies.ModerateComment, Restore: policies.RestoreComment, ForceDelete: policies.ForceDeleteComment,
		}).Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.Body)) })
	panel := halogen.NewPanel("audit", policies.ViewPanel).Renderer(react.New()).Tenant[models.Publication]().Resources(posts, comments)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) { options.Packages = append(options.Packages, panel) }))
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.CallAction(admin.From(queue).WithoutRedirects(), queue+"/1", "delete", nil).AssertFound()
	page := admin.Get("/audit/forge/threads?sort=-comments_count").AssertOK()
	rows := page.Prop[[]thread]("records.data")
	if len(rows) != 60 {
		t.Fatalf("got %d threads", len(rows))
	}
	// The first article keeps comments 31, 61, 91 and 121 after all 29 complete threads.
	row := rows[29]
	if row.ID != 1 || *row.CommentsCount != 4 || !*row.CommentsExists || *row.CommentsSumID != 304 || *row.CommentsAvgID != 76 ||
		*row.CommentsMaxID != 121 || *row.CommentsMinID != 31 || row.CommentsMaxCreatedAt == nil || row.CommentsMaxCreatedAt.IsZero() {
		t.Fatalf("first article's aggregates: %+v", page.Prop[any]("records.data.29"))
	}
	if *rows[30].CommentsExists || *rows[30].CommentsCount != 0 || rows[30].CommentsAvgID != nil || rows[30].CommentsMaxID != nil || rows[30].CommentsMinID != nil || rows[30].CommentsMaxCreatedAt != nil {
		t.Fatalf("an empty thread's aggregates: %+v", page.Prop[any]("records.data.30"))
	}
	admin.Get("/audit/forge/threads/1/edit?list=sort%3D-comments_count").AssertOK().ReloadOnly("recordNavigation").
		AssertProp("recordNavigation.previous", strconv.FormatInt(rows[28].ID, 10)).
		AssertProp("recordNavigation.next", strconv.FormatInt(rows[30].ID, 10)).
		AssertProp("recordNavigation.position", 30)
}
