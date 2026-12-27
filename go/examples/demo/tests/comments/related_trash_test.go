package comments

import (
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// No list of The Forge shows the records of a soft-deleting resource's relationship.
type (
	discussion struct {
		model.Model

		ID       int64            `json:"id"`
		Opening  *models.Comment  `json:"opening,omitzero" model:"has_one,foreign_key=post_id,of_many=oldest"`
		Comments []models.Comment `json:"comments,omitzero" model:"has_many,foreign_key=post_id"`
		Exported []models.Comment `json:"exported,omitzero" model:"has_many,foreign_key=post_id"`
	}
	report struct {
		model.Model

		ID      int64           `json:"id"`
		Comment *models.Comment `json:"comment,omitzero" model:"belongs_to,foreign_key=id"`
	}
)

func (discussion) TableName() string { return "posts" }

func (report) TableName() string { return "comments" }

func TestARelationshipColumnAndItsExportLeaveOutTheRecordsInTheTrash(t *testing.T) {
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	client := fixture(t,
		panels.NewResource[models.Comment]().Policy(policy).
			SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
			Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }),
		panels.NewResource[discussion]().Policy(open[discussion]()).WithoutCreatePage().
			Table(func(d *discussion) *table.Table {
				return table.New(table.NewTextColumn(&d.Opening.AuthorName), table.NewRelationshipTextColumn(&d.Comments, func(c *models.Comment) *string { return &c.AuthorName }))
			}).
			Export(func(d *discussion) *export.Exporter {
				return export.New(export.NewRelationshipColumn(&d.Exported, func(c *models.Comment) *string { return &c.AuthorName }))
			}).
			ToolbarActions(action.NewExportAction()),
		panels.NewResource[report]().Policy(open[report]()).WithoutCreatePage().
			Table(func(r *report) *table.Table {
				return table.New(table.NewTextColumn(&r.Comment.AuthorName))
			}),
	)
	ctx := client.Context()
	comments := model.Query[models.Comment]().WhereEq("post_id", 1)
	opening, err := comments.OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := comments.Update(ctx, db.Values{"author_name": "Kept"}); err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &opening, db.Values{"author_name": "Deleted", "deleted_at": time.Now()}); err != nil {
		t.Fatal(err)
	}
	kept, err := comments.WhereNull("deleted_at").Count(ctx)
	if err != nil || kept == 0 {
		t.Fatalf("the first post keeps %d comments: %v", kept, err)
	}
	editor := tests.As(t, client, models.RoleEditor)
	rowOf := func(list string, id int64) map[string]any {
		t.Helper()
		for _, row := range editor.Get("/fixture/" + list + "?per_page=100").AssertOK().Prop[[]map[string]any]("records.data") {
			if row["id"] == float64(id) {
				return row
			}
		}
		t.Fatalf("%s lists no %d", list, id)
		return nil
	}

	shown := rowOf("discussions", 1)
	if names := shown["comments__author_name"]; !slices.Equal(names.([]any), slices.Repeat([]any{"Kept"}, kept)) {
		t.Errorf("the comments show %v", names)
	}
	if name := shown["opening__author_name"]; name != nil {
		t.Errorf("the opening comment shows %v", name)
	}
	file := halogentest.ExportRows(t, editor, "/fixture/discussions", halogentest.ExportChoice{Keys: []string{"1"}})
	names := strings.Join(slices.Repeat([]string{"Kept"}, kept), ", ")
	if want := []string{"", names, names}; len(file) != 2 || !slices.Equal(file[1], want) {
		t.Errorf("the export holds %q, not %q", file, want)
	}
	if name := rowOf("reports", opening.ID)["comment__author_name"]; name != "Deleted" {
		t.Errorf("a record names its comment in the trash as %v", name)
	}
}

type (
	topic struct {
		model.Model

		ID         int64       `json:"id"`
		Posts      []topicPost `json:"posts,omitzero" model:"belongs_to_many,table=post_tag,parent_column=tag_id,related_column=post_id"`
		PostsCount *int64      `json:"posts_count,omitzero" model:"count"`
		PostsSumID *int64      `json:"posts_sum_id,omitzero" model:"sum=posts.id"`
	}
	topicPost struct {
		models.Post

		Join struct {
			TagID int64 `json:"tag_id"`
		} `json:"join" model:"join"`
	}
)

func (topic) TableName() string { return "tags" }

// The posts' trash here is those with a publication date.
func TestARelationshipThroughJoinRowsLeavesOutTheRecordsInTheTrash(t *testing.T) {
	policy := open[models.Post]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	client := fixture(t,
		panels.NewResource[models.Post]().Policy(policy).
			SoftDeletes(func(p *models.Post) **time.Time { return &p.PublishedAt }).
			Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }),
		panels.NewResource[topic]().Policy(open[topic]()).WithoutCreatePage().
			Table(func(o *topic) *table.Table {
				return table.New(table.NewRelationshipTextColumn(&o.Posts, func(t *topicPost) *string { return &t.Title }), table.NewCountTextColumn(&o.Posts))
			}),
	)
	topics := tests.As(t, client, models.RoleEditor).Get("/fixture/topics").AssertOK().Prop[[]map[string]any]("records.data")
	if len(topics) == 0 {
		t.Fatal("the list has no topic")
	}
	for _, row := range topics {
		kept, err := db.Table("posts").Join("post_tag", "post_tag.post_id", "=", "posts.id").
			WhereEq("post_tag.tag_id", int64(row["id"].(float64))).WhereNull("posts.published_at").Pluck[string](client.Context(), "posts.title")
		if err != nil {
			t.Fatal(err)
		}
		titles := row["posts__title"].([]any)
		if len(titles) == 0 || len(titles) != len(kept) || slices.ContainsFunc(titles, func(title any) bool { return !slices.Contains(kept, title.(string)) }) {
			t.Errorf("topic %v shows %v, not %v", row["id"], titles, kept)
		}
		if row["posts_count"] != float64(len(kept)) {
			t.Errorf("topic %v counts %v posts, not %d", row["id"], row["posts_count"], len(kept))
		}
	}
}

func TestAListSortsByASumThroughJoinRows(t *testing.T) {
	policy := open[models.Post]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	topics := panels.NewResource[topic]().Policy(open[topic]()).WithoutCreatePage().
		Table(func(o *topic) *table.Table {
			return table.New(table.NewSumTextColumn(&o.Posts, func(t *topicPost) *int64 { return &t.ID }).Sortable()).Paginated(100)
		})
	posts := panels.NewResource[models.Post]().Policy(policy).
		SoftDeletes(func(p *models.Post) **time.Time { return &p.PublishedAt }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	for name, c := range map[string]struct {
		resources []halogen.PanelResource[models.User]
		kept      string
	}{
		"every post":         {[]halogen.PanelResource[models.User]{topics}, "1 = 1"},
		"those out of trash": {[]halogen.PanelResource[models.User]{posts, topics}, "posts.published_at is null"},
	} {
		t.Run(name, func(t *testing.T) {
			client := fixture(t, c.resources...)
			rows := tests.As(t, client, models.RoleEditor).Get("/fixture/topics?sort=-posts_sum_id").AssertOK().Prop[[]topic]("records.data")
			if len(rows) < 2 {
				t.Fatalf("the list has %d topics", len(rows))
			}
			var sums []int64
			for _, row := range rows {
				ids, err := db.Table("posts").Join("post_tag", "post_tag.post_id", "=", "posts.id").
					WhereEq("post_tag.tag_id", row.ID).WhereRaw(c.kept).Pluck[int64](client.Context(), "posts.id")
				if err != nil {
					t.Fatal(err)
				}
				var want int64
				for _, id := range ids {
					want += id
				}
				if *row.PostsSumID != want {
					t.Errorf("topic %d adds up to %d, not %d", row.ID, *row.PostsSumID, want)
				}
				sums = append(sums, -want)
			}
			if !slices.IsSorted(sums) {
				t.Errorf("the topics add up to %v, out of order", sums)
			}
		})
	}
}

func TestASearchThroughARelationshipLeavesOutTheRecordsInTheTrash(t *testing.T) {
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	client := fixture(t,
		panels.NewResource[models.Comment]().Policy(policy).
			SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
			Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }),
		panels.NewResource[discussion]().Policy(open[discussion]()).WithoutCreatePage().
			Table(func(d *discussion) *table.Table {
				return table.New(
					table.NewRelationshipTextColumn(&d.Comments, func(c *models.Comment) *string { return &c.AuthorName }).Searchable(),
					table.NewTextColumn(&d.Opening.Body).SearchableIndividually(),
				)
			}).
			Export(func(*discussion) *export.Exporter { return export.New() }).
			ToolbarActions(action.NewExportAction(), action.NewDeleteBulkAction()),
		panels.NewResource[report]().Policy(open[report]()).WithoutCreatePage().
			Table(func(r *report) *table.Table {
				return table.New(table.NewTextColumn(&r.Comment.AuthorName).Searchable())
			}),
	)
	ctx := client.Context()
	gone, err := model.Query[models.Comment]().WhereEq("post_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &gone, db.Values{"author_name": "Zyzzyva", "body": "Zyzzyva", "deleted_at": time.Now()}); err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor)
	found := func(list string) []any {
		t.Helper()
		var ids []any
		for _, row := range editor.Get("/fixture/" + list).AssertOK().Prop[[]map[string]any]("records.data") {
			ids = append(ids, row["id"])
		}
		return ids
	}
	everyMatch := func() {
		t.Helper()
		editor.WithoutRedirects().From("/fixture/discussions").
			PostJSON("/fixture/discussions/bulk-actions/delete?search=zyzzyva", map[string]any{"all": true, "except": []string{}, "input": map[string]any{}}).
			AssertRedirect("/fixture/discussions")
	}
	isLeft := func() bool {
		t.Helper()
		left, err := model.Query[discussion]().WhereEq("id", 1).Exists(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return left
	}

	for _, search := range []string{"search=zyzzyva", "search_columns[opening__body]=zyzzyva"} {
		if ids := found("discussions?" + search); ids != nil {
			t.Errorf("%s finds the posts %v by a comment in the trash", search, ids)
		}
	}
	if file := halogentest.ExportRows(t, editor, "/fixture/discussions", halogentest.ExportChoice{Query: "search=zyzzyva"}); len(file) != 1 {
		t.Errorf("the export holds %q by a comment in the trash", file[1:])
	}
	everyMatch()
	if !isLeft() {
		t.Error("a run on every match took a post by a comment in the trash")
	}
	if ids := found("reports?search=zyzzyva"); !slices.Equal(ids, []any{float64(gone.ID)}) {
		t.Errorf("the search by the comment that a record names finds %v", ids)
	}

	if err := model.Update(ctx, &gone, db.Values{"deleted_at": nil}); err != nil {
		t.Fatal(err)
	}
	for _, search := range []string{"search=zyzzyva", "search_columns[opening__body]=zyzzyva"} {
		if ids := found("discussions?" + search); !slices.Equal(ids, []any{float64(1)}) {
			t.Errorf("%s finds the posts %v by a restored comment", search, ids)
		}
	}
	everyMatch()
	if isLeft() {
		t.Error("a run on every match left the post of a restored comment")
	}
}
