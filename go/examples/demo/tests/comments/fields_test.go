package comments

import (
	"context"
	"errors"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

func everyone() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

func staffOnly() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAuthor {
			return auth.Deny("Authors keep to their posts.")
		}
		return nil
	}
}

func open[M any]() Policy[M] {
	each := func(*M) auth.Ability[models.User] { return everyone() }

	return Policy[M]{ViewAny: everyone, Create: everyone, Update: each, Delete: each, Reorder: everyone}
}

func fixture(t *testing.T, resources ...halogen.PanelResource[models.User]) *laraveltest.Client {
	t.Helper()

	return serve(t, halogen.NewPanel("fixture", everyone).Resources(resources...))
}

func serve(t *testing.T, panel *halogen.Panel[models.User]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel.Renderer(renderer)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

// They belong to the title whose ID is 1.
func forgeSections(r *Resource[models.Category]) *Resource[models.Category] {
	return r.Policy(open[models.Category]()).
		Scope(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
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
	sections := forgeSections(panels.NewResource[models.Category]()).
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
			for i, record := range records {
				if record.Position != int32(i+1) {
					t.Errorf("AfterReorder saw %s at position %d, want %d", record.Slug, record.Position, i+1)
				}
			}
			if records[0].Slug == "web" {
				return errors.New("the menu could not be published")
			}
			return nil
		})
	client := fixture(t, sections)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	order := []string{"releases", "news", "industry", "tutorials", "databases", "web", "opinion"}
	reorder := func(slugs []string) *webtest.Response {
		t.Helper()
		before, after = nil, nil
		keys := make([]any, len(slugs))
		for i, slug := range slugs {
			keys[i] = slug
		}
		return halogentest.Reorder(editor.From("/fixture/categories"), "/fixture/categories", keys...)
	}

	reorder(order).AssertFound()
	if !slices.Equal(before, order) || !slices.Equal(after, order) {
		t.Errorf("the hooks saw %v before and %v after, not %v", before, after, order)
	}

	for _, lead := range []string{"opinion", "web"} {
		proposed := slices.Clone(order)
		i := slices.Index(proposed, lead)
		proposed[0], proposed[i] = proposed[i], proposed[0]
		reorder(proposed).AssertServerError()
		wantAfter := proposed
		if lead == "opinion" {
			wantAfter = nil
		}
		if !slices.Equal(before, proposed) || !slices.Equal(after, wantAfter) {
			t.Errorf("leading with %s, the hooks saw %v before and %v after", lead, before, after)
		}
		stored, err := model.Query[models.Category]().WhereEq("publication_id", 1).OrderBy("position").Pluck[string](client.Context(), "slug")
		if err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(stored, order) {
			t.Errorf("the refused reorder left %v, want %v", stored, order)
		}
	}
}

func TestAReorderHookNeedsAReorderableTable(t *testing.T) {
	sections := forgeSections(panels.NewResource[models.Category]()).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		AfterReorder(func(context.Context, []*models.Category) error { return nil })
	err := halogen.NewPanel("fixture", everyone).Resources(sections).Check()
	if err == nil || !strings.Contains(err.Error(), "it has a reorder hook, but its table isn't reorderable") {
		t.Errorf("the boot error is %v", err)
	}
}

func TestAReadOnlyTableRefusesItsReorder(t *testing.T) {
	sections := forgeSections(panels.NewResource[models.Category]()).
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
	client := fixture(t, sections)

	tests.As(t, client, models.RoleViewer).WithoutRedirects().Get("/fixture/categories").AssertOK().
		AssertProp("resource.table.readOnly", true).
		AssertPropMissing("resource.table.reorderable")
	halogentest.Reorder(tests.As(t, client, models.RoleViewer).WithoutRedirects().From("/fixture/categories"), "/fixture/categories", "releases").AssertForbidden()
	tests.As(t, client, models.RoleEditor).WithoutRedirects().Get("/fixture/categories").AssertOK().AssertProp("resource.table.reorderable", true)
}

// The View page's infolist shows the count of its meetups, and draws this year's.
type venue struct {
	model.Model

	ID           int64    `json:"id"`
	Name         string   `json:"name"`
	Meetups      []meetup `json:"meetups,omitzero" model:"has_many"`
	MeetupsCount *int64   `json:"meetups_count,omitzero" model:"count"`
}

type meetup struct {
	model.Model

	ID       int64     `json:"id"`
	VenueID  *int64    `json:"venue_id"`
	Title    string    `json:"title"`
	Online   bool      `json:"online"`
	StartsAt time.Time `json:"starts_at"`
}

func TestACountAndASparklineEntryReadTheRelatedResourcesRecordsForItsUser(t *testing.T) {
	venues := panels.NewResource[venue]().
		Policy(open[venue]()).
		Table(func(v *venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		Infolist(func(v *venue) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&v.Name), entries.NewCountTextEntry(&v.Meetups).Label("Meetups booked"),
				entries.NewSparklineEntry(&v.Meetups, func(m *meetup) *time.Time { return &m.StartsAt }).Per(schema.IntervalYear).Last(1))
		})
	// The meetups that authors may list are none, and the others list those
	// held on site.
	meetups := panels.NewResource[meetup]().
		Policy(Policy[meetup]{
			ViewAny: staffOnly, Create: everyone,
			Update: func(*meetup) auth.Ability[models.User] { return everyone() },
			Delete: func(*meetup) auth.Ability[models.User] { return everyone() },
		}).
		Scope(func(query *model.Builder[meetup]) *model.Builder[meetup] {
			return query.WhereEq("online", false)
		}).
		Table(func(m *meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	client := fixture(t, venues, meetups)
	ctx := client.Context()
	busiest, err := model.Query[venue]().WithCount("meetups").OrderByCountDesc("meetups").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	onSite, err := model.Query[meetup]().WhereEq("venue_id", busiest.ID).WhereEq("online", false).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	year := time.Date(time.Now().UTC().Year(), time.January, 1, 0, 0, 0, 0, time.UTC)
	thisYear, err := model.Query[meetup]().WhereEq("venue_id", busiest.ID).WhereEq("online", false).
		WhereGe("starts_at", year).WhereLt("starts_at", year.AddDate(1, 0, 0)).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	page := "/fixture/venues/" + strconv.FormatInt(busiest.ID, 10)

	tests.As(t, client, models.RoleEditor).WithoutRedirects().Get(page).AssertOK().AssertProp("record.meetups_count", float64(onSite)).
		AssertProp("record.meetups_trend_starts_at", []any{float64(thisYear)})
	tests.As(t, client, models.RoleAuthor).WithoutRedirects().Get(page).AssertOK().AssertProp("record.meetups_count", nil).
		AssertProp("record.meetups_trend_starts_at", nil)
}

func TestAListSearchesAndSortsThroughItsOwnFunctionsAndTintsItsRows(t *testing.T) {
	posts := panels.NewResource[models.Post]().
		Policy(open[models.Post]()).
		Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Slug)).
				SearchFunc(func(_ context.Context, query *model.Builder[models.Post], _ *models.User, search string) (*model.Builder[models.Post], error) {
					return query.WhereEq("slug", search), nil
				}).
				DefaultSortBy(table.NewNamedSort("shortest_title", table.SortDirectionAsc).
					OrderFunc(func(query *model.Builder[models.Post], direction table.SortDirection) *model.Builder[models.Post] {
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
	client := fixture(t, posts)
	ctx := client.Context()
	shortest, err := model.Query[models.Post]().WhereEq("publication_id", 1).OrderByRaw("length(title)").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	featured, err := model.Query[models.Post]().WhereEq("publication_id", 1).WhereEq("featured", true).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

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

func TestARowLinksToTheSafeURLThatItsTableGives(t *testing.T) {
	posts := panels.NewResource[models.Post]().
		Policy(open[models.Post]()).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Slug).Searchable()).
				RecordURLFunc(func(_ context.Context, p *models.Post) (string, error) {
					if p.Featured {
						return "javascript:alert(1)", nil
					}
					return "/blog/" + p.Slug, nil
				})
		})
	client := fixture(t, posts)
	ctx := client.Context()
	featured, err := model.Query[models.Post]().WhereEq("featured", true).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	plain, err := model.Query[models.Post]().WhereEq("featured", false).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	for slug, want := range map[string]*string{featured.Slug: nil, plain.Slug: new("/blog/" + plain.Slug)} {
		list := editor.Get("/fixture/posts?search=" + url.QueryEscape(slug)).AssertOK()
		urls := list.Prop[schema.RecordURLs]("recordUrls")
		if len(urls) == 0 {
			t.Fatal("the list gives its rows no URL")
		}
		for _, row := range list.Prop[[]map[string]any]("records.data") {
			if row["slug"] != slug {
				continue
			}
			got, listed := urls[strconv.FormatFloat(row["id"].(float64), 'f', -1, 64)]
			if !listed || (got == nil) != (want == nil) || got != nil && *got != *want {
				t.Errorf("the row of %s links to %v, not %v", slug, got, want)
			}
		}
	}
}

func TestAnExportOfTheTrashHoldsTheDeletedComments(t *testing.T) {
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	client := fixture(t, panels.NewResource[models.Comment]().
		Policy(policy).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextColumn(&c.AuthorName)).Filters(table.NewTrashedFilter())
		}).
		Export(func(*models.Comment) *export.Exporter { return export.New() }).
		ToolbarActions(action.NewExportAction()))
	ctx := client.Context()
	deleted, err := model.Query[models.Comment]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &deleted, db.Values{"author_name": "Deleted reader", "deleted_at": time.Now()}); err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor)
	choice := halogentest.ExportChoice{Format: "csv", Keys: []string{strconv.FormatInt(deleted.ID, 10)}}
	for query, want := range map[string]int{"": 0, "filter[trashed]=false": 1, "filter[trashed]=true": 1} {
		choice.Query = query
		rows := halogentest.ExportRows(t, editor, "/fixture/comments", choice)
		if len(rows) != want+1 || want == 1 && !slices.Contains(rows[1], "Deleted reader") {
			t.Errorf("the export of %q holds %q", query, rows)
		}
	}
}

func TestASectionsParentSelectLeavesOutTheSectionBeingEdited(t *testing.T) {
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required(), form.NewSelect(&c.ParentID).Relationship(&c.Parent, &c.Parent.Name).IgnoreRecord())
		}).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	news, opinion := category(t, client, "news"), category(t, client, "opinion")

	offered := func(query string) []string {
		var labels []string
		for _, option := range editor.GetJSON("/fixture/categories/fields/parent_id/options" + query).AssertOK().JSON[[]map[string]any]() {
			labels = append(labels, option["label"].(string))
		}
		return labels
	}
	if create := offered(""); !slices.Contains(create, "News") {
		t.Errorf("the create page offers %v, without News", create)
	}
	if edit := offered("?record=news"); slices.Contains(edit, "News") || !slices.Contains(edit, "Opinion") {
		t.Errorf("the edit page of News offers %v", edit)
	}
	editor.WithHeader("If-Match", "*").PatchJSON("/fixture/categories/news", map[string]any{"name": "News", "parent_id": news.ID}).AssertUnprocessable().AssertInvalid("parent_id")
	editor.WithHeader("If-Match", "*").PatchJSON("/fixture/categories/news", map[string]any{"name": "News", "parent_id": opinion.ID}).AssertFound()
	if saved := category(t, client, "news"); saved.ParentID == nil || *saved.ParentID != opinion.ID {
		t.Errorf("News sits under %v, not Opinion", saved.ParentID)
	}
}

func TestARelationshipFilterKeepsToTheRecordsItsQueryOffers(t *testing.T) {
	posts := panels.NewResource[models.Post]().
		Policy(open[models.Post]()).
		Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Searchable(&p.User.Email).
				Filters(table.NewRelationshipSelectFilter(&p.User, &p.User.Name).
					Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
						return query.WhereEq("role", models.RoleAuthor)
					}))
		})
	client := fixture(t, posts)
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
	staff := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	staff.Get("/fixture/posts?search="+url.QueryEscape(author.Email)).AssertOK().
		AssertProp("records.total", float64(byWriter[author.ID]))
	staff.Get("/fixture/posts?filter[user]="+strconv.FormatInt(author.ID, 10)).AssertOK().
		AssertProp("records.total", float64(byWriter[author.ID]))
	// The filter offers no editor, so it keeps none of their posts.
	staff.Get("/fixture/posts?filter[user]="+strconv.FormatInt(editor.ID, 10)).AssertOK().
		AssertProp("records.total", float64(0))
}

func TestAScopeAndAQueryFuncBothNarrowAResource(t *testing.T) {
	client := fixture(t, panels.NewResource[models.Post]().
		Policy(open[models.Post]()).
		Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
			return query.WhereEq("publication_id", 1).OrWhere("publication_id", "=", 2)
		}).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
			return query.WhereEq("user_id", user.ID), nil
		}).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))
	author, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	own, err := model.Query[models.Post]().WhereEq("user_id", author.ID).WhereIn("publication_id", []int64{1, 2}).Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&author).WithoutRedirects().Get("/fixture/posts").AssertOK().AssertProp("records.total", float64(own))
}

func away[M any](context.Context, *model.Builder[M], *models.User) (*model.Builder[M], error) {
	return nil, web.Errorf(http.StatusServiceUnavailable, "The archive is away.")
}

func TestAnErrorOfAQueryFuncAnswersWhateverReadsItsQuery(t *testing.T) {
	// An error cancels the queries beside it, which may end the connection that a test's requests share.
	for _, path := range []string{"/fixture/comments", "/fixture/posts?tab=away", "/fixture/posts?filter[away]=1", "/fixture/posts/fields/category_id/options"} {
		t.Run(path, func(t *testing.T) {
			client := fixture(t,
				forgeSections(panels.NewResource[models.Category]()).
					Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }),
				panels.NewResource[models.Comment]().Policy(open[models.Comment]()).QueryFunc(away[models.Comment]).
					Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }),
				panels.NewResource[models.Post]().Policy(open[models.Post]()).
					Table(func(p *models.Post) *table.Table {
						return table.New(table.NewTextColumn(&p.Title)).
							Tabs(table.NewTab("all"), table.NewTab("away").QueryFunc(away[models.Post])).
							Filters(table.NewQueryFilter("away").QueryFunc(away[models.Post]))
					}).
					Form(func(p *models.Post) *form.Form {
						return form.New(
							form.NewTextInput(&p.Title).Required(),
							form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).QueryFunc(away[models.Category]).Required(),
						)
					}),
			)
			editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
			if strings.HasPrefix(path, "/fixture/posts") {
				editor.Get("/fixture/posts").AssertOK()
			}
			editor.Get(path).AssertStatus(http.StatusServiceUnavailable)
		})
	}
}

func TestAListsOwnQueriesKeepToTheTenantTheResourceAndTheTrash(t *testing.T) {
	posts := panels.NewResource[models.Post]().
		Policy(open[models.Post]()).
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	flagged := "203.0.113.9"
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	comments := panels.NewResource[models.Comment]().
		Policy(policy).
		TenantOwnershipRelationship(func(c *models.Comment) **models.Post { return &c.Post }).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		Scope(func(query *model.Builder[models.Comment]) *model.Builder[models.Comment] {
			return query.WhereEq("status", models.CommentStatusApproved).OrWhere("status", "=", models.CommentStatusSpam)
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextColumn(&c.AuthorName)).
				SearchFunc(func(_ context.Context, query *model.Builder[models.Comment], _ *models.User, search string) (*model.Builder[models.Comment], error) {
					return query.WhereEq("author_name", search).OrWhere("author_email", "=", search), nil
				}).
				Tabs(table.NewTab("all"), table.NewTab("flagged").
					Scope(func(query *model.Builder[models.Comment]) *model.Builder[models.Comment] {
						return query.WhereEq("status", models.CommentStatusSpam).OrWhere("ip_address", "=", flagged)
					}))
		})
	client := serve(t, halogen.NewPanel("fixture", everyone).Tenant[models.Publication]().Resources(posts, comments))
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
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	searched := editor.Get("/fixture/forge/comments?search=either@example.test").AssertOK()
	halogentest.ReadList(t, searched).
		AssertCountTableRecords(2).
		AssertCanSeeTableRecords(approved.ID, spam.ID).
		AssertCanNotSeeTableRecords(outside...)

	tab := editor.Get("/fixture/forge/comments?tab=flagged&search=either@example.test").AssertOK()
	halogentest.ReadList(t, tab).
		AssertCountTableRecords(1).
		AssertCanSeeTableRecords(spam.ID).
		AssertCanNotSeeTableRecords(outside...)
}

func TestEachPageSearchesItsOwnFieldOfTwoOnOneColumn(t *testing.T) {
	offers := func(slug string) func(*model.Builder[models.Category]) *model.Builder[models.Category] {
		return func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
			return query.WhereEq("slug", slug)
		}
	}
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			parent := func(slug string) *form.Select {
				return form.NewSelect(&c.ParentID).Relationship(&c.Parent, &c.Parent.Name).Scope(offers(slug)).TableSelect()
			}

			return form.New(
				form.NewTextInput(&c.Name).Required(),
				parent("news").HiddenOn(schema.OperationEdit),
				parent("opinion").HiddenOn(schema.OperationCreate),
			)
		}).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	editor := tests.As(t, client, models.RoleEditor)
	fields := "/fixture/categories/fields/parent_id"
	for query, want := range map[string]string{"": "News", "?record=news": "Opinion"} {
		found := editor.GetJSON(fields + "/options" + query).AssertOK().JSON[[]schema.SelectOption]()
		offered := halogentest.ReadSelectTable(t, editor.GetJSON(fields+"/table"+query)).Options
		for _, options := range [][]schema.SelectOption{found, offered} {
			if len(options) != 1 || options[0].Label != want {
				t.Errorf("the page of %q offers %v, not %s", query, options, want)
			}
		}
	}
}
