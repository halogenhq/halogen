// Package fields tests builders over The Forge's tables and seed that its
// panels place in a later wave, or that the magazine has no place for, on
// fixture resources of a panel of their own.
package fields

import (
	"context"
	"errors"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// everyone lets every member of the fixture panel do what it decides.
func everyone() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// staffOnly lets every member but the authors do what it decides.
func staffOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAuthor {
			return auth.Deny("Authors keep to their posts.")
		}
		return nil
	}
}

// open is the policy of a fixture resource, which every member may do
// everything with.
func open[M any]() halogen.Policy[M, models.User] {
	each := func(*M) auth.Ability[models.User] { return everyone() }

	return halogen.Policy[M, models.User]{ViewAny: everyone, Create: everyone, Update: each, Delete: each, Reorder: everyone}
}

// fixture starts The Forge on its seed with a panel at /fixture that lists
// resources, and returns it with the browser of the first member of each
// role.
func fixture(t *testing.T, resources ...halogen.AnyResource) (*laraveltest.Client, func(role string) *webtest.Client) {
	t.Helper()

	return serve(t, halogen.NewPanel("fixture", everyone()).Resources(resources...))
}

// serve starts The Forge on its seed with panel, drawn by the fixture
// renderer, and returns it with the browser of the first member of each
// role.
func serve(t *testing.T, panel *halogen.Panel[models.User]) (*laraveltest.Client, func(role string) *webtest.Client) {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel.Renderer(renderer)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	return client, func(role string) *webtest.Client { return as(client.Client.NewBrowser(), role).WithoutRedirects() }
}

// forgeSections are The Forge's sections, of the title whose ID is 1.
func forgeSections(r *halogen.Resource[models.Category, models.User]) *halogen.Resource[models.Category, models.User] {
	return r.Policy(open[models.Category]()).
		QueryFunc(func(query *model.Builder[models.Category], _ *models.User) *model.Builder[models.Category] {
			return query.WhereEq("publication_id", 1)
		})
}

func TestTheHooksAroundAReorderSeeTheSectionsInTheirNewOrder(t *testing.T) {
	var before, after []string
	slugs := func(records []*models.Category) []string {
		var named []string
		for _, record := range records {
			named = append(named, record.Slug)
		}
		return named
	}
	sections := forgeSections(halogen.NewResource[models.Category, models.User]()).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				DefaultSortBy(table.NewSort(&c.Position, table.SortDirectionAsc)).
				WithoutPagination().
				Reorderable(&c.Position)
		}).
		BeforeReorder(func(_ context.Context, records []*models.Category) error {
			before = slugs(records)
			if records[0].Slug == "opinion" {
				return errors.New("opinion never leads the menu")
			}
			return nil
		}).
		AfterReorder(func(_ context.Context, records []*models.Category) error {
			after = slugs(records)
			return nil
		})
	client, as := fixture(t, sections)
	editor := as("editor")
	order := []string{"releases", "news", "industry", "tutorials", "databases", "web", "opinion"}

	halogentest.Reorder(editor.From("/fixture/categories"), "/fixture/categories", order...).AssertFound()
	if !slices.Equal(before, order) || !slices.Equal(after, order) {
		t.Errorf("the hooks saw %v before and %v after, not %v", before, after, order)
	}

	led := append([]string{"opinion"}, order[:6]...)
	halogentest.Reorder(editor.From("/fixture/categories"), "/fixture/categories", led...).AssertServerError()
	first, err := model.Query[models.Category]().WhereEq("publication_id", 1).OrderBy("position").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if first.Slug != "releases" {
		t.Errorf("a refused reorder moved %s to the top", first.Slug)
	}
}

func TestAReorderHookNeedsAReorderableTable(t *testing.T) {
	err := forgeSections(halogen.NewResource[models.Category, models.User]()).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		AfterReorder(func(context.Context, []*models.Category) error { return nil }).
		Boot()
	if err == nil || !strings.Contains(err.Error(), "it has a reorder hook, but its table isn't reorderable") {
		t.Errorf("the boot error is %v", err)
	}
}

func TestAReadOnlyTableRefusesItsReorder(t *testing.T) {
	sections := forgeSections(halogen.NewResource[models.Category, models.User]()).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).
				DefaultSortBy(table.NewSort(&c.Position, table.SortDirectionAsc)).
				WithoutPagination().
				Reorderable(&c.Position).
				ReadOnlyFor(func() auth.Ability[models.User] {
					return func(_ context.Context, user *models.User) error {
						if user.Role == models.RoleViewer {
							return nil
						}
						return auth.Deny("Staff reorder the menu.")
					}
				})
		})
	_, as := fixture(t, sections)

	as("viewer").Get("/fixture/categories").AssertOK().
		AssertProp("resource.table.readOnly", true).
		AssertPropMissing("resource.table.reorderable")
	halogentest.Reorder(as("viewer").From("/fixture/categories"), "/fixture/categories", "releases").AssertForbidden()
	as("editor").Get("/fixture/categories").AssertOK().AssertProp("resource.table.reorderable", true)
}

// venue is a fixture of a venue with the count of its meetups, which the
// View page's infolist shows.
type venue struct {
	ID           int64    `json:"id"`
	Name         string   `json:"name"`
	Meetups      []meetup `json:"meetups,omitzero" model:"has_many"`
	MeetupsCount *int64   `json:"meetups_count,omitzero" model:"count"`
}

// meetup is a fixture of a meetup at a venue.
type meetup struct {
	ID      int64  `json:"id"`
	VenueID *int64 `json:"venue_id"`
	Title   string `json:"title"`
	Online  bool   `json:"online"`
}

func TestACountEntryCountsTheRelatedResourcesRecordsForItsUser(t *testing.T) {
	venues := halogen.NewResource[venue, models.User]().
		Policy(open[venue]()).
		Table(func(v *venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		Infolist(func(v *venue) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&v.Name), entries.NewCountTextEntry(&v.Meetups).Label("Meetups booked"))
		})
	// The meetups that authors may list are none, and the others list those
	// held on site.
	meetups := halogen.NewResource[meetup, models.User]().
		Policy(halogen.Policy[meetup, models.User]{
			ViewAny: staffOnly, Create: everyone,
			Update: func(*meetup) auth.Ability[models.User] { return everyone() },
			Delete: func(*meetup) auth.Ability[models.User] { return everyone() },
		}).
		QueryFunc(func(query *model.Builder[meetup], _ *models.User) *model.Builder[meetup] {
			return query.WhereEq("online", false)
		}).
		Table(func(m *meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	client, as := fixture(t, venues, meetups)
	ctx := client.Context()
	busiest, err := model.Query[venue]().WithCount("meetups").OrderByCountDesc("meetups").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	onSite, err := model.Query[meetup]().WhereEq("venue_id", busiest.ID).WhereEq("online", false).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	page := "/fixture/venues/" + strconv.FormatInt(busiest.ID, 10)

	as("editor").Get(page).AssertOK().AssertProp("record.meetups_count", float64(onSite))
	as("author").Get(page).AssertOK().AssertProp("record.meetups_count", nil)
}

func TestAListSearchesAndSortsThroughItsOwnFunctionsAndTintsItsRows(t *testing.T) {
	posts := halogen.NewResource[models.Post, models.User]().
		Policy(open[models.Post]()).
		QueryFunc(func(query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Slug)).
				SearchFunc(func(query *model.Builder[models.Post], _ *models.User, search string) *model.Builder[models.Post] {
					return query.WhereEq("slug", search)
				}).
				DefaultSortBy(table.NewNamedSort("shortest_title", table.SortDirectionAsc).
					QueryFunc(func(query *model.Builder[models.Post], direction table.SortDirection) *model.Builder[models.Post] {
						if direction == table.SortDirectionDesc {
							return query.OrderByRaw("length(title) desc")
						}
						return query.OrderByRaw("length(title)")
					})).
				RecordColorFunc(func(p *models.Post) schema.Color {
					if p.Featured {
						return schema.ColorWarning
					}
					return ""
				})
		})
	client, as := fixture(t, posts)
	ctx := client.Context()
	shortest, err := model.Query[models.Post]().WhereEq("publication_id", 1).OrderByRaw("length(title)").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	featured, err := model.Query[models.Post]().WhereEq("publication_id", 1).WhereEq("featured", true).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := as("editor")

	editor.Get("/fixture/posts").AssertOK().
		AssertProp("resource.table.searchable", true).
		AssertProp("query.sort.0.name", "shortest_title").
		AssertProp("records.data.0.slug", shortest.Slug)
	editor.Get("/fixture/posts?sort=-shortest_title").AssertOK().AssertProp("query.sort.0.descending", true)
	editor.Get("/fixture/posts?search="+featured.Slug).AssertOK().
		AssertProp("records.data.0.slug", featured.Slug).
		AssertProp("records.data.0.$color", "warning").
		AssertPropMissing("records.data.1")
}

func TestARelationshipFilterKeepsToTheRecordsItsQueryOffers(t *testing.T) {
	posts := halogen.NewResource[models.Post, models.User]().
		Policy(open[models.Post]()).
		QueryFunc(func(query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Searchable(table.NewRelatedSearch(&p.User, "email")).
				Filters(table.NewRelationshipSelectFilter(&p.User, "name").
					QueryFunc(func(query *model.Builder[models.User], _ *models.User) *model.Builder[models.User] {
						return query.WhereEq("role", models.RoleAuthor)
					}))
		})
	client, as := fixture(t, posts)
	ctx := client.Context()
	written, err := model.Query[models.Post]().With("user").WhereEq("publication_id", 1).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	byWriter := map[int64]int{}
	var author, editor *models.User
	for _, post := range written {
		byWriter[post.UserID]++
		switch post.User.Role {
		case models.RoleAuthor:
			author = post.User
		case models.RoleEditor, models.RoleAdmin:
			editor = post.User
		}
	}
	if author == nil || editor == nil {
		t.Fatal("the seed's Forge has no post by an author and one by an editor")
	}
	staff := as("editor")

	staff.Get("/fixture/posts?search="+url.QueryEscape(author.Email)).AssertOK().
		AssertProp("records.total", float64(byWriter[author.ID]))
	staff.Get("/fixture/posts?filter[user]="+strconv.FormatInt(author.ID, 10)).AssertOK().
		AssertProp("records.total", float64(byWriter[author.ID]))
	// The filter offers no editor, so it keeps none of their posts.
	staff.Get("/fixture/posts?filter[user]="+strconv.FormatInt(editor.ID, 10)).AssertOK().
		AssertProp("records.total", float64(0))
}

func TestAListsOwnQueriesKeepToTheTenantTheResourceAndTheTrash(t *testing.T) {
	posts := halogen.NewResource[models.Post, models.User]().
		Policy(open[models.Post]()).
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	flagged := "203.0.113.9"
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	comments := halogen.NewResource[models.Comment, models.User]().
		Policy(policy).
		TenantOwnershipRelationship(func(c *models.Comment) **models.Post { return &c.Post }).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		QueryFunc(func(query *model.Builder[models.Comment], _ *models.User) *model.Builder[models.Comment] {
			return query.WhereEq("status", models.CommentStatusApproved).OrWhere("status", "=", models.CommentStatusSpam)
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextColumn(&c.AuthorName)).
				SearchFunc(func(query *model.Builder[models.Comment], _ *models.User, search string) *model.Builder[models.Comment] {
					return query.WhereEq("author_name", search).OrWhere("author_email", "=", search)
				}).
				Tabs(table.NewTab("all"), table.NewTab("flagged").
					QueryFunc(func(query *model.Builder[models.Comment], _ *models.User) *model.Builder[models.Comment] {
						return query.WhereEq("status", models.CommentStatusSpam).OrWhere("ip_address", "=", flagged)
					}))
		})
	client, as := serve(t, halogen.NewPanel("fixture", everyone()).Tenant[models.Publication]().Resources(posts, comments))
	ctx := client.Context()
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	forgePost, err := model.Query[models.Post]().WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	anvilPost := &models.Post{PublicationID: anvil.ID, UserID: forgePost.UserID, Title: "Rust on the RP2350", Slug: "rust-on-the-rp2350"}
	if err := model.Create(ctx, anvilPost); err != nil {
		t.Fatal(err)
	}
	deleted := time.Now()
	comment := func(name string, post int64, status models.CommentStatus, ip *string, deletedAt *time.Time) *models.Comment {
		c := &models.Comment{PostID: post, AuthorName: name, AuthorEmail: "either@example.test", Body: "Either way.", Status: status, IPAddress: ip, DeletedAt: deletedAt}
		if err := model.Create(ctx, c); err != nil {
			t.Fatal(err)
		}
		return c
	}
	approved := comment("Approved here", forgePost.ID, models.CommentStatusApproved, nil, nil)
	spam := comment("Spam here", forgePost.ID, models.CommentStatusSpam, nil, nil)
	pending := comment("Pending here", forgePost.ID, models.CommentStatusPending, &flagged, nil)
	elsewhere := comment("Approved at The Anvil", anvilPost.ID, models.CommentStatusApproved, &flagged, nil)
	trashed := comment("Approved and deleted", forgePost.ID, models.CommentStatusApproved, &flagged, &deleted)
	outside := []any{pending.ID, elsewhere.ID, trashed.ID}
	editor := as("editor")

	searched := editor.Get("/fixture/forge/comments?search=either@example.test").AssertOK()
	halogentest.AssertCountTableRecords(t, searched, 2)
	halogentest.AssertCanSeeTableRecords(t, searched, approved.ID, spam.ID)
	halogentest.AssertCanNotSeeTableRecords(t, searched, outside...)

	tab := editor.Get("/fixture/forge/comments?filter[tab]=flagged&search=either@example.test").AssertOK()
	halogentest.AssertCountTableRecords(t, tab, 1)
	halogentest.AssertCanSeeTableRecords(t, tab, spam.ID)
	halogentest.AssertCanNotSeeTableRecords(t, tab, outside...)
}
