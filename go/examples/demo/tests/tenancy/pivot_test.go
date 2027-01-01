package tenancy

import (
	"context"
	"strconv"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// Records owned through a join table, with a fixture panel, the press desk
// at /press, and its roster of the staff, whom the join table of their
// titles links to each title they work for: no two of a title's staff share
// a name, while two titles may each have someone of the same name. The
// publisher shares every venue between its titles, so the reference app
// places no record owned through a join table.

func anyone() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

func anyoneOf(*models.User) auth.Ability[models.User] {
	return anyone()
}

// Its roster is owned through the staff's titles, and a host's own service
// hires a writer and puts them on the title's staff itself.
func roster() *halogen.Resource[models.User, models.User] {
	return halogen.For[models.User]().NewResource[models.User]().
		Slug("roster").
		TenantOwnershipRelationship(func(u *models.User) *[]models.Publication { return &u.Publications }).
		CreateRecordFunc(func(ctx context.Context, u *models.User) (*models.User, error) {
			u.Email, u.Password, u.Role = "hired@forge.example.test", "unused", models.RoleAuthor
			if err := model.Create(ctx, u); err != nil {
				return nil, err
			}
			forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
			if err != nil {
				return nil, err
			}
			return u, model.Attach(ctx, &forge, u)
		}).
		Policy(halogen.Policy[models.User, models.User]{ViewAny: anyone, Create: anyone, Update: anyoneOf, Delete: anyoneOf}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255).Unique())
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(table.NewTextColumn(&u.Name).Searchable(), table.NewCountTextColumn(&u.Posts).Sortable(),
				table.NewAvgTextColumn(&u.Posts, func(p *models.Post) **int32 { return &p.ReadingTime }).Sortable())
		})
}

func titlePosts() *halogen.Resource[models.Post, models.User] {
	anyPost := func(*models.Post) auth.Ability[models.User] { return anyone() }

	return halogen.For[models.User]().NewResource[models.Post]().WithoutCreatePage().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Policy(halogen.Policy[models.Post, models.User]{ViewAny: anyone, Create: anyone, Update: anyPost, Delete: anyPost}).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func rosterDesk() *halogen.Panel[models.User] {
	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(roster(), titlePosts())
}

func TestANameIsUniqueWithinTheTitleThatTheJoinTableLinks(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk()))
	ctx := client.Context()
	member(t, ctx, "Mai Tran", "mai.tran@anvil.example.test", title(t, ctx, "anvil"))
	first := member(t, ctx, "Lan Pham", "lan.pham@forge.example.test", title(t, ctx, "forge"))
	second := member(t, ctx, "Hoa Le", "hoa.le@forge.example.test", title(t, ctx, "forge"))
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	rename := func(user *models.User) string { return "/press/forge/roster/" + strconv.FormatInt(user.ID, 10) }

	// The Anvil's Mai Tran leaves the name free at The Forge.
	admin.WithHeader("If-Match", "*").PatchJSON(rename(first), map[string]any{"name": "Mai Tran"}).AssertFound()
	admin.WithHeader("If-Match", "*").PatchJSON(rename(second), map[string]any{"name": "Mai Tran"}).
		AssertUnprocessable().
		AssertInvalid("name")
}

func TestAWriterWhomAServicePutsOnTheTitleIsOnItOnce(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk()))
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)

	admin.WithoutRedirects().PostJSON("/press/forge/roster", map[string]any{"name": "Mai Tran"}).AssertFound()

	halogentest.AssertNotified(t, admin.Get("/press/forge/roster").AssertOK(), schema.StatusSuccess, "User created")
	writer, err := model.Query[models.User]().WhereEq("name", "Mai Tran").With("publications").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if len(writer.Publications) != 1 || writer.Publications[0].Slug != "forge" {
		t.Errorf("the writer is on the titles %v", writer.Publications)
	}
}

func TestAWriterOfTwoTitlesCountsThePostsOfTheOpenOne(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk()))
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	admin := tests.As(t, client, models.RoleAdmin)
	for _, slug := range []string{"forge", "anvil"} {
		publication := title(t, ctx, slug)
		written, err := model.Query[models.Post]().WhereEq("publication_id", publication.ID).WhereEq("user_id", editor.ID).Count(ctx)
		if err != nil || written == 0 {
			t.Fatalf("the editor wrote %d posts of %s, %v", written, slug, err)
		}
		for _, row := range admin.Get("/press/" + slug + "/roster?sort=-posts_count").AssertOK().Prop[[]map[string]any]("records.data") {
			if row["id"] == float64(editor.ID) && row["posts_count"] != float64(written) {
				t.Errorf("%s counts %v posts of the editor, not %d", slug, row["posts_count"], written)
			}
		}
	}
}

func TestAWriterOfTwoTitlesSortsByWhatTheyWroteForTheOpenOne(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk()))
	ctx := client.Context()
	forge, anvil := title(t, ctx, "forge"), title(t, ctx, "anvil")
	short := member(t, ctx, "Mai Tran", "mai.tran@forge.example.test", forge)
	long := member(t, ctx, "Lan Pham", "lan.pham@forge.example.test", forge)
	for _, writer := range []*models.User{short, long} {
		if err := model.Attach(ctx, anvil, writer); err != nil {
			t.Fatal(err)
		}
	}
	for i, post := range []struct {
		title   *models.Publication
		writer  *models.User
		minutes int32
	}{{forge, short, 100}, {forge, long, 200}, {anvil, short, 900}, {anvil, long, 300}} {
		create(t, ctx, &models.Post{PublicationID: post.title.ID, UserID: post.writer.ID, Title: "A long read", Slug: "a-long-read-" + strconv.Itoa(i), ReadingTime: &post.minutes})
	}
	admin := tests.As(t, client, models.RoleAdmin)

	for slug, want := range map[string][2]float64{"forge": {200, 100}, "anvil": {900, 300}} {
		rows := admin.Get("/press/" + slug + "/roster?sort=-posts_avg_reading_time").AssertOK().Prop[[]map[string]any]("records.data")
		if got := [2]any{rows[0]["posts_avg_reading_time"], rows[1]["posts_avg_reading_time"]}; got != [2]any{want[0], want[1]} {
			t.Errorf("%s sorts by %v, not %v", slug, got, want)
		}
	}
}

func member(t *testing.T, ctx context.Context, name, email string, publication *models.Publication) *models.User {
	t.Helper()
	user := create(t, ctx, &models.User{Name: name, Email: email, Password: "unused", Role: models.RoleAuthor})
	if err := model.Attach(ctx, publication, user); err != nil {
		t.Fatal(err)
	}

	return user
}

func TestTheRosterDoesNotReachAWritersOtherTitle(t *testing.T) {
	client := tests.New(t, withPanel(rosterDesk()))
	ctx := client.Context()
	writer := member(t, ctx, "Mai Tran", "mai.tran@anvil.example.test", title(t, ctx, "anvil"))
	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.ReadList(t, admin.Get("/press/anvil/roster?search=Mai").AssertOK()).AssertCanSeeTableRecords(writer.ID)
	halogentest.AssertTenantIsolation(t, client, "press", roster(), tests.Staff(t, ctx, models.RoleAdmin), title(t, ctx, "forge"), writer)
}
