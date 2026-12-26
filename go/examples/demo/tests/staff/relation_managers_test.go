// Package staff tests the staff and what they run: the managers under a
// staff record, a writer's Posts and Reviews, each kept to the posts
// resource's scope and policy, and their Beats, whose rows show each beat's
// join row; Change author and the relationship selects of an action's
// modal; the activity history; and the dashboards.
package staff

import (
	"cmp"
	"context"
	"fmt"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// reviewer may be nil.
func draft(t *testing.T, ctx context.Context, writer *models.User, reviewer *models.User, title string) models.Post {
	t.Helper()
	post := models.Post{PublicationID: tests.Forge(t, ctx).ID, UserID: writer.ID, Title: title, Stage: models.StageDraft}
	if reviewer != nil {
		post.ReviewerID = &reviewer.ID
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	return post
}

func staffURL(user *models.User) string {
	return fmt.Sprintf("/admin/forge/staff/%d", user.ID)
}

func TestAManagersTableLoadsWhenItsTabAsksForIt(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := tests.AsUser(client.NewBrowser(), author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")

	// The first response lists the tabs, without their tables.
	page := browser.Get(staffURL(author) + "/edit").AssertOK()
	tabs := page.Prop[[]schema.RelationManagerTab]("relationManagers")
	if len(tabs) != 3 || tabs[0].Name != "posts" || tabs[1].Name != "reviewed_posts" || tabs[1].Label != "Reviews" ||
		tabs[2].Name != "categories" || tabs[2].Label != "Beats" || tabs[2].Icon != schema.IconFolder {
		t.Fatalf("the edit page's tabs are %+v", tabs)
	}
	page.AssertPropMissing(posts.Prop()).AssertPropMissing("relationManager:reviewed_posts").AssertPropMissing("relationManager:categories")

	// The tab asks for its table alone, which pages without counting.
	table := halogentest.ReadRelationManager(t, posts.Reload(browser), "posts").
		AssertCanSeeTableRecords(1, 5, 9).
		AssertCanNotSeeTableRecords(2, 3).
		AssertHeaderActionVisible("create").
		AssertHeaderActionHidden("associate")
	if table.Table.Resource.Slug != "posts" || table.Table.Records.Simple == nil {
		t.Fatalf("the Posts tab's table is %s's, paged as %+v", table.Table.Resource.Slug, table.Table.Records)
	}

	// A link to the open tab sends its table with the page, with its own
	// query string.
	searched := halogentest.ReadRelationManager(t, posts.Search("TypeScript").Page(browser).AssertOK(), "posts").
		AssertCanSeeTableRecords(5, 17, 29, 41, 53)
	if keys := searched.Keys(); len(keys) != 5 || searched.Table.Query.Search == nil || *searched.Table.Query.Search != "TypeScript" {
		t.Fatalf("the search found %v under %v", keys, searched.Table.Query.Search)
	}

	// The next page keeps the edit page and the table's query, under the
	// manager's namespace.
	sorted := halogentest.ReadRelationManager(t, posts.Query("sort", "-title").Page(browser).AssertOK(), "posts")
	if sorted.Table.Records.Simple == nil || sorted.Table.Records.Simple.NextPageURL == nil {
		t.Fatalf("the Posts tab has no next page: %+v", sorted.Table.Records)
	}
	next, err := url.Parse(*sorted.Table.Records.Simple.NextPageURL)
	if err != nil {
		t.Fatal(err)
	}
	want := url.Values{"relation": {"posts"}, "posts[sort]": {"-title"}, "posts[page]": {"2"}}
	if next.Path != staffURL(author)+"/edit" || next.Query().Encode() != want.Encode() {
		t.Errorf("the Posts tab's next page is %s", next)
	}
}

func TestAWriterCreatesEditsAndDeletesTheirPosts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := tests.AsUser(client.NewBrowser(), author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")
	events := eventtest.New(client)

	posts.Store(browser.WithoutRedirects(), map[string]any{"title": "From the manager", "stage": "in_review"}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusSuccess, "Created")
	created, err := model.Query[models.Post]().WhereEq("title", "From the manager").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if created.UserID != author.ID || created.Stage != models.StageInReview {
		t.Fatalf("the manager created %+v", created)
	}
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordCreated) bool { return e.Resource == "posts" })

	modal := posts.Edit(browser, created.ID).AssertOK()
	modal.AssertJSONPath("record.title", "From the manager")
	version := modal.JSON[struct {
		Record struct {
			Version any `json:"version"`
		} `json:"record"`
	}]().Record.Version
	posts.Update(browser.WithoutRedirects(), created.ID, map[string]any{"title": "Renamed", "stage": "draft", "version": version}).AssertFound()
	renamed := client.Find[models.Post](created.ID)
	if renamed.Title != "Renamed" || renamed.Stage != models.StageDraft {
		t.Fatalf("the save left %+v", renamed)
	}

	posts.CallAction(browser.WithoutRedirects(), created.ID, "delete", nil).AssertFound()
	if count, err := model.Query[models.Post]().WhereEq("id", created.ID).Count(ctx); err != nil || count != 0 {
		t.Fatalf("the delete left %d posts, %v", count, err)
	}
}

func TestAPostWrittenUnderAStaffRecordNeverTakesAnotherPostsAddress(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := tests.AsUser(client.NewBrowser(), author)
	posts := halogentest.NewRelationManager(staffURL(author), "posts")
	draft(t, ctx, author, nil, "Taken")
	refused := `Another post already has the address "taken". Choose another title.`

	posts.Store(browser.WithoutRedirects(), map[string]any{"title": "Taken", "stage": "draft"}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusDanger, refused)
	if taken, err := model.Query[models.Post]().WhereEq("slug", "taken").Count(ctx); err != nil || taken != 1 {
		t.Fatalf("%d posts have the address taken (%v), not the first alone", taken, err)
	}

	kept := draft(t, ctx, author, nil, "Kept")
	version := posts.Edit(browser, kept.ID).AssertOK().JSON[struct {
		Record struct {
			Version any `json:"version"`
		} `json:"record"`
	}]().Record.Version
	posts.Update(browser.WithoutRedirects(), kept.ID, map[string]any{"title": "Taken", "stage": "draft", "version": version}).AssertFound()
	halogentest.AssertNotified(t, posts.Page(browser), schema.StatusDanger, refused)
	if post := client.Find[models.Post](kept.ID); post.Slug != "kept" {
		t.Fatalf("the refused save moved the post to the address %s", post.Slug)
	}
}

func TestAStaffRecordTheUserCantUpdateIsForbidden(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	theirs := draft(t, ctx, admin, nil, "The admin's")
	posts := halogentest.NewRelationManager(staffURL(admin), "posts")

	posts.Page(editor).AssertForbidden()
	posts.Store(editor, map[string]any{"title": "Sneaky"}).AssertForbidden()
	posts.Edit(editor, theirs.ID).AssertForbidden()
	posts.CallAction(editor, theirs.ID, "delete", nil).AssertForbidden()
	if count, _ := model.Query[models.Post]().WhereEq("title", "Sneaky").Count(ctx); count != 0 {
		t.Fatal("the editor created a post under the admin's record")
	}
}

func TestAPostOutsideThePostResourcesScopeIsInvisible(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// Authors reach only their own posts through the posts resource, and
	// only their own staff record.
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	contributor := tests.Staff(t, client.Context(), models.RoleContributor)
	own := draft(t, ctx, author, author, "Own draft")
	foreign := draft(t, ctx, contributor, author, "Bao's draft")
	draft(t, ctx, author, nil, "Unreviewed")
	browser := tests.AsUser(client.NewBrowser(), author)
	reviews := halogentest.NewRelationManager(staffURL(author), "reviewed_posts")

	read := halogentest.ReadRelationManager(t, reviews.Page(browser).AssertOK(), "reviewed_posts")
	if keys := read.Keys(); !slices.Equal(keys, []string{fmt.Sprint(own.ID)}) {
		t.Fatalf("the Reviews tab lists %v", keys)
	}
	read.AssertRecordActionVisible(own.ID, "view").AssertRecordActionHidden(own.ID, "edit")
	// The Reviews tab lists no Edit, so it edits nothing, and the posts' form
	// locks the reviewer for an author, so its Dissociate releases none.
	reviews.Edit(browser, own.ID).AssertForbidden()
	reviews.CallAction(browser.WithoutRedirects(), foreign.ID, "dissociate", nil).AssertForbidden()
	if reviewer := client.Find[models.Post](foreign.ID).ReviewerID; reviewer == nil || *reviewer != author.ID {
		t.Fatalf("the dissociate released a post out of scope to %v", reviewer)
	}

	// Associating offers the posts of the scope that the user doesn't
	// review yet.
	options := reviews.Linkable(browser, "associate", "").AssertOK().JSON[[]schema.SelectOption]()
	var labels []string
	for _, option := range options {
		labels = append(labels, option.Label)
	}
	if !slices.Contains(labels, "Unreviewed") || slices.Contains(labels, "Own draft") || slices.Contains(labels, "Bao's draft") {
		t.Fatalf("Associate offers %v", labels)
	}
	unrelated := draft(t, ctx, contributor, nil, "Bao's other draft")
	reviews.Link(browser, "associate", unrelated.ID).AssertForbidden()
	if reviewer := client.Find[models.Post](unrelated.ID).ReviewerID; reviewer != nil {
		t.Fatalf("the associate linked a post out of scope to %d", *reviewer)
	}
}

func TestOnlyAnEditorAssignsAndReleasesReviews(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// An author edits their own staff record and their own posts, but the
	// posts' form locks the reviewer for them.
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	own := draft(t, ctx, author, author, "Own draft")
	unreviewed := draft(t, ctx, author, nil, "Unreviewed")
	writer, editor := tests.AsUser(client.NewBrowser(), author), tests.As(t, client, models.RoleEditor)
	reviews := halogentest.NewRelationManager(staffURL(author), "reviewed_posts")
	events := eventtest.New(client)

	reviews.Link(writer.WithoutRedirects(), "associate", unreviewed.ID).AssertForbidden()
	reviews.CallAction(writer.WithoutRedirects(), own.ID, "dissociate", nil).AssertForbidden()
	if client.Find[models.Post](unreviewed.ID).ReviewerID != nil || client.Find[models.Post](own.ID).ReviewerID == nil {
		t.Fatal("an author changed a post's reviewer")
	}

	reviews.Link(editor.WithoutRedirects(), "associate", unreviewed.ID).AssertFound()
	halogentest.AssertNotified(t, reviews.Page(editor), schema.StatusSuccess, "Đã thêm")
	if reviewer := client.Find[models.Post](unreviewed.ID).ReviewerID; reviewer == nil || *reviewer != author.ID {
		t.Fatalf("the editor's associate left the reviewer %v", reviewer)
	}
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Action == "associate" && e.Key == fmt.Sprint(unreviewed.ID)
	})
	reviews.CallAction(editor.WithoutRedirects(), own.ID, "dissociate", nil).AssertFound()
	if client.Find[models.Post](own.ID).ReviewerID != nil {
		t.Fatal("the editor's dissociate kept the reviewer")
	}
}

func TestTheViewPagesManagersLeaveOutTheBuiltInWrites(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	viewer := tests.As(t, client, models.RoleViewer)
	writer := tests.Staff(t, client.Context(), models.RoleAuthor)
	post := draft(t, ctx, writer, nil, "Read only")
	posts := halogentest.NewRelationManager(staffURL(writer), "posts")

	view := viewer.Get(posts.Search("Read only").ViewPageURL()).AssertOK().AssertInertia("Halogen/Resources/View")
	halogentest.ReadRelationManager(t, view, "posts").
		AssertCanSeeTableRecords(post.ID).
		AssertHeaderActionHidden("create").
		AssertHeaderActionVisible("export").
		AssertRecordActionHidden(post.ID, "publish").
		AssertRecordActionHidden(post.ID, "delete")

	// The viewer may view the staff member but not update them, so the
	// manager's writes are forbidden.
	posts.CallAction(viewer, post.ID, "delete", nil).AssertForbidden()
	posts.CallAction(viewer, post.ID, "publish", nil).AssertForbidden()
}

func TestTheTabsCountWhatAwaitsAfterThePageShows(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	draft(t, ctx, author, author, "Awaiting")
	page := tests.AsUser(client.NewBrowser(), author).Get(staffURL(author) + "/edit").AssertOK().AssertDeferred("relationManagerBadges")
	badges := page.LoadDeferredProps().Prop[map[string]schema.NavigationBadge]("relationManagerBadges")
	if badge := badges["reviewed_posts"]; badge.Label != "1" || badge.Color != schema.ColorWarning || badge.Tooltip == nil || *badge.Tooltip != "Awaiting review" {
		t.Fatalf("the Reviews tab's badge is %+v", badge)
	}
	if badge, ok := badges["posts"]; !ok || badge.Label == "0" {
		t.Fatalf("the Posts tab's badge is %+v", badge)
	}
}

func TestAnAdminExportsOneWritersPostsWithTheirFees(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin, editor := tests.Staff(t, client.Context(), models.RoleAdmin), tests.Staff(t, client.Context(), models.RoleEditor)
	writer := tests.Hire(t, client.Context(), models.RoleAuthor, "writer@forge.test")
	other := tests.Hire(t, client.Context(), models.RoleAuthor, "other@forge.test")
	paid := draft(t, ctx, writer, nil, "Paid feature")
	paid.Fee = new(int64(1_500_000))
	if err := model.Save(ctx, &paid); err != nil {
		t.Fatal(err)
	}
	draft(t, ctx, writer, nil, "Short note")
	draft(t, ctx, other, nil, "Someone else's")
	posts := staffURL(writer) + "/relations/posts"

	// The header offers the export beside Create.
	tab := halogentest.NewRelationManager(staffURL(writer), "posts")
	halogentest.ReadRelationManager(t, tab.Page(tests.AsUser(client.NewBrowser(), admin)).AssertOK(), "posts").
		AssertHeaderActionVisible("create").
		AssertHeaderActionVisible("export")

	// cells returns each row's cells under header, by the row's title.
	cells := func(rows [][]string, header string) map[string]string {
		column := slices.IndexFunc(rows[0], func(cell string) bool { return strings.HasPrefix(cell, header) })
		byTitle := map[string]string{}
		for _, row := range rows[1:] {
			if column >= 0 {
				byTitle[row[0]] = row[column]
			} else {
				byTitle[row[0]] = ""
			}
		}
		return byTitle
	}

	// The file holds the writer's posts alone, searched as the table is,
	// with the fee of each.
	rows := halogentest.ExportRows(t, tests.AsUser(client.NewBrowser(), admin), posts, halogentest.ExportChoice{})
	if fees := cells(rows, "Fee"); len(fees) != 2 || fees["Paid feature"] != "1500000" || fees["Short note"] != "0" {
		t.Errorf("the admin's file holds %q", rows)
	}
	rows = halogentest.ExportRows(t, tests.AsUser(client.NewBrowser(), admin), posts, halogentest.ExportChoice{Query: "posts[search]=Paid"})
	if titles := cells(rows, "Title"); len(titles) != 1 || titles["Paid feature"] == "" {
		t.Errorf("the search's file holds %q", rows)
	}

	// An editor's file leaves the fees out, which the table doesn't show
	// them.
	rows = halogentest.ExportRows(t, tests.AsUser(client.NewBrowser(), editor), posts, halogentest.ExportChoice{})
	if slices.ContainsFunc(rows[0], func(cell string) bool { return strings.HasPrefix(cell, "Fee") }) || len(rows) != 3 {
		t.Errorf("the editor's file holds %q", rows)
	}

	// Another writer's record exports their posts, never this one's.
	rows = halogentest.ExportRows(t, tests.AsUser(client.NewBrowser(), admin), staffURL(other)+"/relations/posts", halogentest.ExportChoice{})
	if titles := cells(rows, "Title"); len(titles) != 1 || titles["Someone else's"] == "" {
		t.Errorf("the other writer's file holds %q", rows)
	}

	// A writer exports nothing from a colleague's record, which is outside
	// the writer's scope.
	colleague := tests.Hire(t, client.Context(), models.RoleAuthor, "colleague@forge.test")
	halogentest.Export(tests.AsUser(client.NewBrowser(), colleague), posts, halogentest.ExportChoice{}).AssertNotFound()
}

func TestABeatsRowShowsItsJoinRowAndAnAttachAddsOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	admin := tests.As(t, client, models.RoleAdmin)
	editor := tests.Hire(t, ctx, models.RoleEditor, "beats@forge.test")
	field := models.Category{PublicationID: forge.ID, Name: "Field reports", Slug: "field-reports"}
	releases := models.Category{PublicationID: forge.ID, Name: "Release notes", Slug: "release-notes"}
	for _, section := range []*models.Category{&field, &releases} {
		if err := model.Create(ctx, section); err != nil {
			t.Fatal(err)
		}
	}
	since := date.Of(time.Date(2024, time.March, 1, 0, 0, 0, 0, time.UTC))
	if err := model.AttachWith(ctx, editor, map[int64]db.Values{field.ID: {"lead_editor": true, "since": since}}, "categories"); err != nil {
		t.Fatal(err)
	}
	beats := halogentest.NewRelationManager(staffURL(editor), "categories")
	prop := beats.Prop()

	beats.Page(admin).AssertOK().
		AssertPropCount(prop+".records.data", 1).
		AssertProp(prop+".records.data.0.name", "Field reports").
		AssertProp(prop+".records.data.0.lead_editor", true).
		AssertProp(prop+".records.data.0.since", "2024-03-01").
		AssertProp(prop+".resource.table.columns.1.name", "lead_editor").
		AssertProp(prop+".resource.table.columns.2.name", "since").
		AssertProp(prop+".resource.table.headerActions.0.name", "attach").
		// The attach modal asks for the beat's lead and start below its picker.
		AssertProp(prop+".resource.table.headerActions.0.schema.1.name", "lead_editor").
		AssertProp(prop+".resource.table.headerActions.0.schema.2.name", "since")

	// The sections' own table offers those that the editor doesn't cover yet.
	offered := halogentest.ReadSelectTable(t, beats.LinkableTable(admin, "attach", url.Values{}))
	if offered.Resource.Slug != "categories" || slices.ContainsFunc(offered.Options, func(option schema.SelectOption) bool { return option.Label == "Field reports" }) ||
		!slices.ContainsFunc(offered.Options, func(option schema.SelectOption) bool { return option.Label == "Release notes" }) {
		t.Errorf("the table of %s offers %+v", offered.Resource.Slug, offered.Options)
	}
	// A header action whose picker opens no table, or a field that the manager's form lacks, has none.
	beats.LinkableTable(admin, "detach", url.Values{}).AssertNotFound()
	beats.SelectTable(admin, "name", url.Values{}).AssertForbidden()

	// A start that isn't a date is refused, and nothing is attached.
	beats.AttachWith(admin, map[string]any{"since": "next spring"}, releases.ID).AssertInvalid("since")
	if covered, err := model.Related[models.Category](editor, "categories").Count(ctx); err != nil || covered != 1 {
		t.Fatalf("the editor covers %d sections, %v", covered, err)
	}

	// An attached beat takes the lead and the start that the modal set.
	beats.AttachWith(admin.WithoutRedirects(), map[string]any{"lead_editor": true, "since": "2026-12-01"}, releases.ID).AssertFound()
	var rows []struct {
		CategoryID int64      `db:"category_id"`
		LeadEditor bool       `db:"lead_editor"`
		Since      *date.Date `db:"since"`
	}
	if err := db.Table("category_user").WhereEq("user_id", editor.ID).OrderBy("category_id").GetInto(ctx, &rows); err != nil {
		t.Fatal(err)
	}
	if len(rows) != 2 || rows[0].CategoryID != field.ID || !rows[0].LeadEditor || rows[0].Since == nil || rows[0].Since.String() != "2024-03-01" ||
		rows[1].CategoryID != releases.ID || !rows[1].LeadEditor || rows[1].Since == nil || rows[1].Since.String() != "2026-12-01" {
		t.Fatalf("the editor's beats are %+v", rows)
	}
}

// A beat's edit modal holds its lead and its start below the section's own
// fields, and a save writes them into the beat.
func TestAnEditOfABeatWritesItsJoinRow(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	admin := tests.As(t, client, models.RoleAdmin)
	editor := tests.Hire(t, ctx, models.RoleEditor, "lead@forge.test")
	news := models.Category{PublicationID: forge.ID, Name: "News desk", Slug: "news-desk"}
	if err := model.Create(ctx, &news); err != nil {
		t.Fatal(err)
	}
	since := date.Of(time.Date(2024, time.March, 1, 0, 0, 0, 0, time.UTC))
	if err := model.AttachWith(ctx, editor, map[int64]db.Values{news.ID: {"lead_editor": false, "since": since}}, "categories"); err != nil {
		t.Fatal(err)
	}
	beats := halogentest.NewRelationManager(staffURL(editor), "categories")

	modal := beats.Edit(admin, news.Slug).AssertOK()
	modal.AssertJSONPath("record.join_row.lead_editor", false)
	modal.AssertJSONPath("record.join_row.since", "2024-03-01")
	version := modal.JSON[struct {
		Record struct {
			Version any `json:"version"`
		} `json:"record"`
	}]().Record.Version

	saved := map[string]any{
		"name":     "News desk",
		"slug":     "news-desk",
		"join_row": map[string]any{"lead_editor": true, "since": "2025-01-06"},
		"version":  version,
	}
	beats.Update(admin.WithoutRedirects(), news.Slug, saved).AssertFound()
	var rows []struct {
		LeadEditor bool       `db:"lead_editor"`
		Since      *date.Date `db:"since"`
	}
	if err := db.Table("category_user").WhereEq("user_id", editor.ID).GetInto(ctx, &rows); err != nil {
		t.Fatal(err)
	}
	if len(rows) != 1 || !rows[0].LeadEditor || rows[0].Since == nil || rows[0].Since.String() != "2025-01-06" {
		t.Fatalf("the editor's beat is %+v", rows)
	}
}

func TestAReviewerWalksTheQueueByAuthorThroughItsCursorAndBack(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	writers := []*models.User{tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleContributor), editor}
	// Several drafts of one writer tie on the author, and their keys order them.
	for i := range 14 {
		draft(t, ctx, writers[i%len(writers)], editor, fmt.Sprintf("Draft %d", i))
	}
	browser := tests.AsUser(client.NewBrowser(), editor)
	reviews := halogentest.NewRelationManager(staffURL(editor), "reviewed_posts")
	read := func(m *halogentest.RelationManager) ([]string, *schema.CursorPaginator) {
		t.Helper()
		manager := halogentest.ReadRelationManager(t, m.Page(browser).AssertOK(), "reviewed_posts")
		if manager.Table.Records.Cursor == nil {
			t.Fatalf("the Reviews tab pages as %+v", manager.Table.Records)
		}
		return manager.Keys(), manager.Table.Records.Cursor
	}

	// walk reads the queue from its first page to its last through the cursors, each post once. An empty sort is the
	// queue's own order.
	walk := func(sort string) ([]string, [][]string, *schema.CursorPaginator) {
		t.Helper()
		var walked []string
		var pages [][]string
		at := reviews.Query("sort", sort)
		for {
			keys, page := read(at)
			walked, pages = append(walked, keys...), append(pages, keys)
			if page.NextCursor == nil {
				if len(pages) < 2 {
					t.Fatalf("the queue by %q fits one page: %v", sort, walked)
				}
				for i, key := range walked {
					if slices.Contains(walked[:i], key) {
						t.Fatalf("the walk by %q shows %s twice: %v", sort, key, walked)
					}
				}
				return walked, pages, page
			}
			if len(walked) > 100 {
				t.Fatalf("the walk by %q never ends: %v", sort, pages[:3])
			}
			at = reviews.Query("sort", sort).Query("cursor", *page.NextCursor)
		}
	}
	queue, _, _ := walk("")
	ids := make([]int64, len(queue))
	for i, key := range queue {
		ids[i], _ = strconv.ParseInt(key, 10, 64)
	}
	posts, err := model.Query[models.Post]().With("user").WhereIn("id", ids).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}

	for _, sort := range []string{"user__name", "-user__name"} {
		walked, pages, end := walk(sort)
		ordered := slices.SortedFunc(slices.Values(posts), func(a, b models.Post) int {
			by := cmp.Or(strings.Compare(a.User.Name, b.User.Name), cmp.Compare(a.ID, b.ID))
			if sort[0] == '-' {
				return -by
			}
			return by
		})
		want := make([]string, len(ordered))
		for i, post := range ordered {
			want[i] = fmt.Sprint(post.ID)
		}
		if !slices.Equal(walked, want) {
			t.Errorf("the walk by %s is %v, not %v", sort, walked, want)
		}

		if end.PrevCursor == nil {
			t.Fatalf("the last page by %s has no way back", sort)
		}
		if back, _ := read(reviews.Query("sort", sort).Query("cursor", *end.PrevCursor)); !slices.Equal(back, pages[len(pages)-2]) {
			t.Errorf("back from the last page by %s is %v, not %v", sort, back, pages[len(pages)-2])
		}
	}
}

const alreadyOut = "This post is already out, so its review is over."

func lockedReviews() *halogen.Panel[models.User] {
	everyone := func(context.Context, *models.User) error { return nil }
	all := func() auth.Ability[models.User] { return everyone }
	panels := halogen.For[models.User]()

	return halogen.NewPanel("desk", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(
			panels.NewResource[models.Post]().
				TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
				Policy(halogen.Policy[models.Post, models.User]{
					ViewAny: all, Create: all,
					Update: func(*models.Post) auth.Ability[models.User] { return everyone },
					Delete: func(*models.Post) auth.Ability[models.User] { return everyone },
				}).
				Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
				Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }),
			panels.NewResource[models.User]().
				Slug("reviewers").
				WithoutTenantScope().
				Policy(halogen.Policy[models.User, models.User]{
					ViewAny: all, Create: all,
					Update: func(*models.User) auth.Ability[models.User] { return everyone },
					Delete: func(*models.User) auth.Ability[models.User] { return everyone },
				}).
				Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
				Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
				RelationManagers(panels.NewRelationManager(func(u *models.User) *[]models.Post { return &u.ReviewedPosts }).
					RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
					FormLockedFunc(func(_ context.Context, post *models.Post) (string, error) {
						if post.Published {
							return alreadyOut, nil
						}
						return "", nil
					}).
					Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
					Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
					HeaderActions(action.NewAssociateAction()).
					RecordActions(action.NewEditAction(), action.NewDissociateAction()).
					ToolbarActions(action.NewDissociateBulkAction())),
		)
}

func TestALockedRecordIsNeitherAssociatedNorDissociated(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, lockedReviews())
	}))
	ctx := client.Context()
	author := tests.Staff(t, ctx, models.RoleAuthor)
	locked := draft(t, ctx, author, author, "Out already")
	open := draft(t, ctx, author, author, "Still a draft")
	free := draft(t, ctx, author, nil, "Out without a review")
	for _, post := range []*models.Post{&locked, &free} {
		if err := model.Update(ctx, post, db.Values{"published": true}); err != nil {
			t.Fatal(err)
		}
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	reviews := halogentest.NewRelationManager(fmt.Sprintf("/desk/forge/reviewers/%d", author.ID), "reviewed_posts")

	refused := func() {
		t.Helper()
		halogentest.AssertNotified(t, reviews.Page(editor), schema.StatusDanger, alreadyOut)
	}
	reviews.Update(editor, locked.ID, map[string]any{"title": "Changed"}).AssertFound()
	refused()
	reviews.CallAction(editor, locked.ID, "dissociate", nil).AssertFound()
	refused()
	reviews.Link(editor, "associate", free.ID).AssertFound()
	refused()
	if reviewer := client.Find[models.Post](locked.ID).ReviewerID; reviewer == nil || *reviewer != author.ID {
		t.Errorf("the dissociate left the locked post's reviewer %v", reviewer)
	}
	if reviewer := client.Find[models.Post](free.ID).ReviewerID; reviewer != nil {
		t.Errorf("the associate gave the locked post the reviewer %d", *reviewer)
	}

	// A selection releases the open record and rejects the locked one.
	reviews.CallBulkAction(editor, "dissociate", []any{locked.ID, open.ID}, nil).AssertFound()
	if client.Find[models.Post](locked.ID).ReviewerID == nil {
		t.Error("the bulk dissociate released the locked post")
	}
	if client.Find[models.Post](open.ID).ReviewerID != nil {
		t.Error("the bulk dissociate kept the open post")
	}
}
