package staff

import (
	"context"
	"fmt"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const topWriters = "/admin/forge/staff/lenses/top-writers"

// The seed's posts run out of the quarter, so that a test's own are its only ones.
func emptyQuarter(t *testing.T, ctx context.Context) {
	t.Helper()
	if _, err := model.Query[models.Post]().Update(ctx, db.Values{"published_at": time.Now().AddDate(0, 0, -100)}); err != nil {
		t.Fatal(err)
	}
}

// count posts of writer that readers got today, one from before the quarter, and a draft.
func publish(t *testing.T, ctx context.Context, writer *models.User, count int) {
	t.Helper()
	forge, now := tests.Forge(t, ctx), time.Now().Truncate(time.Second)
	posts := []models.Post{{Title: "Last quarter", Published: true, PublishedAt: new(now.AddDate(0, 0, -100))}, {Title: "Draft"}}
	for i := range count {
		posts = append(posts, models.Post{Title: fmt.Sprintf("This quarter %d", i), Published: true, PublishedAt: &now})
	}
	for _, post := range posts {
		post.PublicationID, post.UserID = forge.ID, writer.ID
		post.Title = fmt.Sprintf("%s, by %s", post.Title, writer.Email)
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}
}

func TestTheQuartersWritersAreListedFromTheMostPostsDown(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emptyQuarter(t, ctx)
	author, contributor := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleContributor)
	publish(t, ctx, contributor, 1)
	publish(t, ctx, author, 2)
	publish(t, ctx, tests.Staff(t, ctx, models.RoleViewer), 0)

	editor := tests.As(t, client, models.RoleEditor)
	page := editor.Get(topWriters).AssertOK().
		AssertProp("resource.slug", "staff").
		AssertProp("resource.lens", "top-writers").
		AssertPropMissing("records.data.0.email").
		AssertPropMissing("records.data.0.posts_this_quarter_sum_fee")
	halogentest.ReadList(t, page).AssertCountTableRecords(2)
	rows := page.Prop[[]struct {
		ID    int64 `json:"id"`
		Posts int   `json:"posts_this_quarter_count"`
	}]("records.data")
	if len(rows) != 2 || rows[0].ID != author.ID || rows[0].Posts != 2 || rows[1].ID != contributor.ID || rows[1].Posts != 1 {
		t.Errorf("the quarter's writers are %+v", rows)
	}
	columns := page.Prop[[]struct {
		Name string `json:"name"`
	}]("resource.table.columns")
	names := make([]string, len(columns))
	for i, column := range columns {
		names[i] = column.Name
	}
	if !slices.Equal(names, []string{"avatar", "name", "role", "posts_this_quarter_count", "roles"}) {
		t.Errorf("an editor's columns are %v", names)
	}
	halogentest.ReadList(t, tests.As(t, client, models.RoleAdmin).Get(topWriters).AssertOK()).
		AssertTableColumnExists("posts_this_quarter_sum_fee")

	// The list and the lens link to each other, in the editor's Vietnamese.
	crumbs := page.Prop[[]schema.Breadcrumb]("resource.breadcrumbs")
	if len(crumbs) != 1 || crumbs[0].Title != "Nhân sự" || crumbs[0].URL == nil || *crumbs[0].URL != "/admin/forge/staff" {
		t.Errorf("the lens's breadcrumbs start with %+v", crumbs)
	}
	list := editor.Get("/admin/forge/staff").AssertOK().AssertPropMissing("resource.lens")
	for active, items := range [][]schema.SubNavigationItem{
		list.Prop[[]schema.SubNavigationItem]("subNavigation"),
		page.Prop[[]schema.SubNavigationItem]("subNavigation"),
	} {
		if len(items) != 2 || items[0].Label != "Nhân sự" || items[0].URL != "/admin/forge/staff" || items[1].Label != "Cây bút hàng đầu" || items[1].URL != topWriters {
			t.Fatalf("the sub-navigation is %+v", items)
		}
		if items[active].IsActive == nil || !*items[active].IsActive || items[1-active].IsActive != nil {
			t.Errorf("the sub-navigation marks another page than %s: %+v", items[active].Label, items)
		}
	}
}

func TestALensOpensForWhoeverListsTheStaffAndReachesNoMoreOfThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author, contributor := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleContributor)
	publish(t, ctx, author, 1)
	publish(t, ctx, contributor, 1)

	// A writer's list holds their own record, and so does the lens.
	halogentest.ReadList(t, tests.As(t, client, models.RoleAuthor).Get(topWriters).AssertOK()).
		AssertCanSeeTableRecords(author.ID).
		AssertCountTableRecords(1)
	tests.As(t, client, models.RoleModerator).Get(topWriters).AssertForbidden()
	tests.As(t, client, models.RoleAdmin).Get("/admin/forge/staff/lenses/worst-writers").AssertNotFound()
}

func TestTheWholeSelectionOfALensIsWhatTheLensLists(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emptyQuarter(t, ctx)
	writer := tests.Hire(t, ctx, models.RoleAuthor, "busy@example.com")
	idle := tests.Hire(t, ctx, models.RoleContributor, "idle@example.com")
	publish(t, ctx, writer, 1)

	// The writer still has posts, so the delete skips them, and no one else was selected.
	tests.As(t, client, models.RoleAdmin).From(topWriters).WithoutRedirects().
		PostJSON(topWriters+"/bulk-actions/delete", map[string]any{"all": true, "input": map[string]any{}}).
		AssertRedirect(topWriters)
	client.AssertModelExists(writer).AssertModelExists(idle)
}

func TestABulkDeleteSkipsAWriterWhosePostsArentHandedOver(t *testing.T) {
	const list = "/admin/forge/staff"
	client := tests.New(t)
	ctx := client.Context()
	writer := tests.Hire(t, ctx, models.RoleAuthor, "busy@example.com")
	departed := tests.Hire(t, ctx, models.RoleContributor, "idle@example.com")
	publish(t, ctx, writer, 1)

	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, "delete", []any{writer.ID, departed.ID}, nil).AssertRedirect(list)
	halogentest.AssertNotified(t, admin.Get(list).AssertOK(), schema.StatusWarning, "Deleted 1, skipped 1")
	client.AssertModelExists(writer).AssertModelMissing(departed)
}

func TestAnAIClientReadsALensByItsName(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emptyQuarter(t, ctx)
	author, contributor := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleContributor)
	publish(t, ctx, contributor, 1)
	publish(t, ctx, author, 2)
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", tests.Staff(t, ctx, models.RoleEditor))

	described := mcp.Tool("describe-resources", map[string]any{"resource": "staff"}).AssertOK().Structured[struct {
		Resources []struct {
			Lenses []struct {
				Name   string `json:"name"`
				Label  string `json:"label"`
				Search struct {
					Columns []string `json:"columns"`
				} `json:"search"`
			} `json:"lenses"`
		} `json:"resources"`
	}]()
	if len(described.Resources) != 1 || len(described.Resources[0].Lenses) != 1 {
		t.Fatalf("the staff are described as %+v", described)
	}
	if lens := described.Resources[0].Lenses[0]; lens.Name != "top-writers" || lens.Label != "Cây bút hàng đầu" || !slices.Equal(lens.Search.Columns, []string{"name"}) {
		t.Errorf("the lens is described as %+v", lens)
	}

	type page struct {
		Count   int `json:"count"`
		Records []struct {
			Key        string         `json:"key"`
			Title      string         `json:"title"`
			Attributes map[string]any `json:"attributes"`
		} `json:"records"`
	}
	listed := mcp.Tool("list-records", map[string]any{"resource": "staff", "lens": "top-writers"}).AssertOK().Structured[page]()
	if listed.Count != 2 || len(listed.Records) != 2 || listed.Records[0].Key != fmt.Sprint(author.ID) || listed.Records[0].Title != author.Name || listed.Records[1].Key != fmt.Sprint(contributor.ID) {
		t.Fatalf("the lens lists %+v", listed)
	}
	for name, shown := range map[string]bool{"posts_this_quarter_count": true, "posts_this_quarter_sum_fee": false, "api_token": false} {
		if _, ok := listed.Records[0].Attributes[name]; ok != shown {
			t.Errorf("an editor's client reads %v", listed.Records[0].Attributes)
		}
	}
	mcp.Tool("list-records", map[string]any{"resource": "staff", "lens": "worst-writers"}).AssertToolError("invalid")
}
