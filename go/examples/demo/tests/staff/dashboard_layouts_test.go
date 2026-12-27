package staff

import (
	"slices"
	"testing"

	"go.laravel.com/db"

	"demo/models"
	"demo/tests"
)

func TestTheHomeKeepsOneLayoutForEachOfTheStaff(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects().From("/admin/forge")
	move := func(names ...string) {
		t.Helper()
		shown := make([]map[string]any, len(names))
		for i, name := range names {
			shown[i] = map[string]any{"name": name}
		}
		admin.PutJSON("/admin/forge/layout", map[string]any{"widgets": shown, "hidden": []string{}}).AssertRedirect("/admin/forge")
	}
	move("next-meetup", "writer-fees")
	first, err := db.Table("dashboard_layouts").Value[string](ctx, "id")
	if err != nil {
		t.Fatal(err)
	}
	move("writer-fees", "next-meetup")
	if last, err := db.Table("dashboard_layouts").Value[string](ctx, "id"); err != nil || last != first {
		t.Errorf("a second write leaves %q in place of %q, %v", last, first, err)
	}
	if rows, err := db.Table("dashboard_layouts").Count(ctx); err != nil || rows != 1 {
		t.Errorf("there are %d layouts, %v", rows, err)
	}
	// The page didn't name the rest, so they show in their declared places.
	if got, want := widgetsOf(admin.Get("/admin/forge").AssertOK()), []string{"audience-overview", "writer-fees", "new-subscribers", "posts-by-category", "pending-comments", "next-meetup"}; !slices.Equal(got, want) {
		t.Errorf("the home shows %v, not %v", got, want)
	}

	// What no layout keeps is left out, rather than failing the page.
	if _, err := db.Table("dashboard_layouts").Update(ctx, db.Values{"widgets": `["next-meetup", {"name": 4}, {"name": "next-meetup", "columnSpan": "half"}, {"name": "writer-fees", "hidden": true}]`}); err != nil {
		t.Fatal(err)
	}
	if got := widgetsOf(admin.Get("/admin/forge").AssertOK()); slices.Contains(got, "writer-fees") || !slices.Contains(got, "next-meetup") {
		t.Errorf("the home shows %v", got)
	}
}
