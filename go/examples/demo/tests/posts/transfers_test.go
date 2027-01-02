package posts

import (
	"context"
	"errors"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestAPartnerPicksTheColumnsOfTheirFileWithTheOriginalURLAndTags(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	syndicated, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereNotNull("canonical_url").With("tags").OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	tags := ""
	for i, tag := range syndicated.Tags {
		if i > 0 {
			tags += "; "
		}
		tags += tag.Name
	}

	// The file keeps the list's order of its columns, whatever order the
	// partner checked them in, and the export's own columns after the
	// table's.
	rows := halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{
		Columns: []string{"tags__name", "canonical_url", "title"},
		Keys:    []string{strconv.FormatInt(syndicated.ID, 10)},
	})
	if want := [][]string{{"Tiêu đề", "URL gốc", "Thẻ"}, {syndicated.Title, *syndicated.CanonicalURL, tags}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the file holds %q, want %q", rows, want)
	}
}

func TestAPartnersFeedImportedTwiceUpdatesItsArticlesRatherThanFilingThemAgain(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)

	// The partner's sheet is separated by semicolons, dates its licences
	// day first, and names a section that the magazine lacks.
	feed := "Title;Original URL;Excerpt;Category;Licence ends\r\n" +
		"Async traits land;https://partner.example/async-traits;What changes for libraries;Gardening;31/12/2026\r\n"
	for range 2 {
		halogentest.Import(editor.From("/admin/forge/posts"), "/admin/forge/posts", "feed.csv", []byte(feed), nil).
			AssertRedirect("/admin/forge/posts").
			// The editor reads the panel in Vietnamese.
			AssertProp("queuedRuns.0.notification.title", "Đã nhập xong")
	}

	imported, err := model.Query[models.Post]().WhereEq("canonical_url", "https://partner.example/async-traits").With("category").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if len(imported) != 1 {
		t.Fatalf("the feed filed %d articles", len(imported))
	}
	article := imported[0]
	if article.Title != "Async traits land" || article.Category == nil || article.Category.Name != "News" ||
		article.ExpiresOn == nil || article.ExpiresOn.String() != "2026-12-31" {
		t.Errorf("the article is filed as %+v, under %+v", article, article.Category)
	}

	// A viewer, who writes no post, files none from a feed.
	tests.As(t, client, models.RoleViewer).Get("/admin/forge/posts/imports/example").AssertForbidden()
}

func TestARowWhoseOriginalURLTwoPostsHaveUpdatesNeither(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	forge := tests.Forge(t, ctx)
	url := "https://partner.example/twice"
	posts, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).OrderBy("id").Limit(2).Pluck[int64](ctx, "id")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[models.Post]().WhereIn("id", posts).Update(ctx, db.Values{"canonical_url": url}); err != nil {
		t.Fatal(err)
	}

	outcome, err := halogentest.ImportRow(t, ctx, "admin", "forge", "posts", editor, [][2]string{{"Title", "Renamed"}, {"Original URL", url}}, nil)
	// The editor reads the panel in Vietnamese.
	if want := halogentest.ImportOutcomeFailed("Nhiều bản ghi khớp dòng này"); err != nil || outcome != want {
		t.Errorf("the row came to %v, %v, want %v", outcome, err, want)
	}
	if renamed, err := model.Query[models.Post]().WhereEq("title", "Renamed").Count(ctx); err != nil || renamed != 0 {
		t.Errorf("the row renamed %d posts, %v", renamed, err)
	}
}

// Tags as a sheet names them, which the form lets through with a name in use. The Forge imports none.
func sheetTags(before func(name string) error) laraveltest.Option {
	panel := halogen.NewPanel("sheets", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		DatabaseNotifications(admin.Notifications).
		Resources(panels.NewResource[models.Tag]().
			TenantOwnershipRelationship(func(t *models.Tag) *int64 { return &t.PublicationID }).
			Policy(Policy[models.Tag]{ViewAny: policies.ViewAnyTags, Create: policies.CreateTag, Update: policies.UpdateTag, Delete: policies.DeleteTag}).
			Form(func(t *models.Tag) *form.Form {
				return form.New(form.NewTextInput(&t.Name).Required(), form.NewTextInput(&t.Handle).Required())
			}).
			Table(func(t *models.Tag) *table.Table { return table.New(table.NewTextColumn(&t.Name)) }).
			MutateBeforeCreate(func(_ context.Context, tag *form.FormData[models.Tag]) error {
				name, _ := tag.Get(&tag.Record().Name)

				return before(name)
			}).
			Import(func(t *models.Tag) *imports.Importer {
				return imports.New(imports.NewColumn(&t.Name), imports.NewColumn(&t.Handle).Sensitive())
			}))

	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
	})
}

func TestARowThatTheDatabaseOrTheApplicationRefusesFailsAlone(t *testing.T) {
	closed := errors.New("the archive is closed")
	client := tests.New(t, sheetTags(func(name string) error {
		if name == "Archive" {
			return closed
		}

		return nil
	}))
	editor := tests.As(t, client, models.RoleEditor)
	// As a file of failed rows that comes back with its handles.
	sheet := "Name,Handle,Error\r\nWasm,wasm,An old reason\r\nWasm,webassembly,\r\nArchive,archive,\r\nZig,zig,\r\n"
	page := halogentest.Import(editor.From("/sheets/forge/tags"), "/sheets/forge/tags", "tags.csv", []byte(sheet), nil).
		AssertRedirect("/sheets/forge/tags").
		AssertProp("queuedRuns.0.notification.title", "Import finished")

	if added := tagsNamed(t, client, "Wasm", "Archive", "Zig"); !slices.Equal(added, []string{"wasm", "zig"}) {
		t.Errorf("the sheet added %q", added)
	}
	rows := halogentest.ReadCSV(t, []byte(editor.Get(page.Prop[string]("queuedRuns.0.notification.actions.0.url")).AssertOK().Body))
	if want := [][]string{{"Name", "Error"}, {"Wasm", "These values can't be saved"}, {"Archive", "Something went wrong with this row"}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the failed rows are %q, want %q", rows, want)
	}
	client.AssertReported(closed)
}

func TestTheReasonOfAFailedRowLeavesOutASensitiveValue(t *testing.T) {
	client := tests.New(t, sheetTags(func(string) error {
		var invalid validation.Errors
		invalid.Add("handle", "Another site has wasm.")

		return &web.InputError{Fields: invalid}
	}))
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	tests.Forge(t, ctx)

	outcome, err := halogentest.ImportRow(t, ctx, "sheets", "forge", "tags", editor, [][2]string{{"Name", "Wasm"}, {"Handle", "wasm"}}, nil)
	if want := halogentest.ImportOutcomeFailed("Another site has •••."); err != nil || outcome != want {
		t.Errorf("the row came to %v, %v, want %v", outcome, err, want)
	}
}

func TestARowThatMeetsADeadlockIsWrittenOnAnotherTry(t *testing.T) {
	waits := true
	client := tests.New(t, sheetTags(func(name string) error {
		if name == "Zig" && waits {
			return &db.QueryError{SQL: "insert", Code: "1020", Err: errors.New("record has changed since last read"), Failure: db.Deadlock}
		}

		return nil
	}))
	fake, workflows := queuetest.New(client), workflowtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	sheet := "Name,Handle\r\nWasm,wasm\r\nZig,zig\r\n"
	halogentest.Import(editor.From("/sheets/forge/tags"), "/sheets/forge/tags", "tags.csv", []byte(sheet), nil).AssertRedirect("/sheets/forge/tags")
	run := halogentest.RunImportWorkflow(t, client, workflows, "tags")
	batch := halogentest.AssertImportQueued(t, fake, "tags", 1)
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertFailed()

	waits = false
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	run.Advance().AssertCompleted()
	if added := tagsNamed(t, client, "Wasm", "Zig"); !slices.Equal(added, []string{"wasm", "zig"}) {
		t.Errorf("the second try left %q", added)
	}
}

// A cache that may be away as a row locks its record.
type flakyCache struct {
	cache.Store
	isAway bool
}

func (c *flakyCache) AcquireLock(ctx context.Context, name, owner string, ttl time.Duration) (bool, error) {
	if c.isAway && strings.Contains(name, "halogen.imports.record:") {
		return false, errors.New("the cache is away")
	}

	return c.Store.AcquireLock(ctx, name, owner, ttl)
}

func TestARowWhoseRecordCouldNotBeLockedIsWrittenOnAnotherTry(t *testing.T) {
	store := &flakyCache{Store: cache.NewMemoryStore(), isAway: true}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) { options.Cache = store }))
	fake, workflows := queuetest.New(client), workflowtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	sheet := "Title,Original URL,Category\r\nLocked out,https://partner.example/locked-out,News\r\n"
	halogentest.Import(editor.From("/admin/forge/posts"), "/admin/forge/posts", "feed.csv", []byte(sheet), nil).AssertRedirect("/admin/forge/posts")
	run := halogentest.RunImportWorkflow(t, client, workflows, "posts")
	batch := halogentest.AssertImportQueued(t, fake, "posts", 1)
	client.Attempt(batch.Jobs[0].(queue.Job)).AssertFailed()

	store.isAway = false
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	run.Advance().AssertCompleted()
	if added, err := model.Query[models.Post]().WhereEq("title", "Locked out").Count(client.Context()); err != nil || added != 1 {
		t.Errorf("the second try added %d posts, %v", added, err)
	}
}

func tagsNamed(t *testing.T, client *laraveltest.Client, names ...string) []string {
	t.Helper()
	ctx := client.Context()
	handles, err := model.Query[models.Tag]().WhereEq("publication_id", tests.Forge(t, ctx).ID).
		WhereIn("name", names).OrderBy("handle").Pluck[string](ctx, "handle")
	if err != nil {
		t.Fatal(err)
	}

	return handles
}

// Posts as an accountant's sheet has them, with fees in cents, which the
// magazine's dong have none of.
func sheetPosts() laraveltest.Option {
	stages := []models.Stage{models.StageDraft, models.StageReady}
	panel := halogen.NewPanel("sheets", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Timezone("Asia/Ho_Chi_Minh").
		DatabaseNotifications(admin.Notifications).
		Resources(panels.NewResource[models.Post]().
			TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
			Policy(Policy[models.Post]{
				ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost,
			}).
			Form(func(p *models.Post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Slug).Required(),
					form.NewSelect(&p.Stage).EnumOptions(stages...),
					form.NewTextInput(&p.Fee).Money("USD").MinorUnits(),
					form.NewDateTimePicker(&p.PublishedAt),
					form.NewToggle(&p.Featured),
				)
			}).
			Table(func(p *models.Post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Slug).Searchable(),
					table.NewTextColumn(&p.Stage).EnumLabels(stages...),
					table.NewTextColumn(&p.Fee).Money("USD").MinorUnits(),
					table.NewTextColumn(&p.PublishedAt).DateTime(),
					table.NewIconColumn(&p.Featured).Boolean(),
				)
			}).
			Export(func(*models.Post) *export.Exporter { return export.New() }).
			Import(func(p *models.Post) *imports.Importer {
				return imports.New(
					imports.NewColumn(&p.Slug), imports.NewColumn(&p.Stage), imports.NewColumn(&p.Fee).Guess("Fee (USD)"),
					imports.NewColumn(&p.PublishedAt), imports.NewColumn(&p.Featured),
				).ResolveRecord(&p.Slug).UpdateOnly()
			}))

	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
	})
}

func TestEachKindOfCellComesBackAsTheValueThatItWentOutFrom(t *testing.T) {
	client := tests.New(t, sheetPosts())
	ctx := client.Context()
	editor, browser := tests.Staff(t, ctx, models.RoleEditor), tests.As(t, client, models.RoleEditor)
	post, err := model.Query[models.Post]().WhereEq("publication_id", tests.Forge(t, ctx).ID).WhereEq("stage", models.StageReady).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	at := time.Date(2026, time.December, 7, 9, 5, 0, 0, time.UTC)
	if _, err := model.Query[models.Post]().WhereEq("id", post.ID).Update(ctx, db.Values{"fee": 1999, "published_at": at, "featured": true}); err != nil {
		t.Fatal(err)
	}
	write := func(cells ...[2]string) halogentest.ImportOutcome {
		t.Helper()
		outcome, err := halogentest.ImportRow(t, ctx, "sheets", "forge", "posts", editor, append([][2]string{{"Slug", post.Slug}}, cells...), nil)
		if err != nil {
			t.Fatal(err)
		}

		return outcome
	}
	assertWritten := func(stage models.Stage, fee *int64, at *time.Time, isFeatured bool) {
		t.Helper()
		written, err := model.Find[models.Post](ctx, post.ID)
		if err != nil {
			t.Fatal(err)
		}
		if written.PublishedAt != nil {
			written.PublishedAt = new(written.PublishedAt.UTC())
		}
		if written.Stage != stage || !reflect.DeepEqual(written.Fee, fee) || !reflect.DeepEqual(written.PublishedAt, at) || written.Featured != isFeatured {
			t.Errorf("the row wrote %s, %v, %v, %v", written.Stage, written.Fee, written.PublishedAt, written.Featured)
		}
	}

	rows := halogentest.ExportRows(t, browser, "/sheets/forge/posts", halogentest.ExportChoice{Keys: []string{strconv.FormatInt(post.ID, 10)}})
	if want := []string{post.Slug, "Ready", "19.99", "2026-12-07T16:05:00+07:00", "true"}; len(rows) != 2 || !slices.Equal(rows[1], want) {
		t.Fatalf("the file holds %q, want %q", rows, want)
	}
	imported := halogentest.ImportOutcomeImported()
	if outcome := write([2]string{"Stage", "draft"}, [2]string{"Fee", ""}, [2]string{"Published at", ""}, [2]string{"Featured", "No"}); outcome != imported {
		t.Fatalf("the row came to %v", outcome)
	}
	assertWritten(models.StageDraft, nil, nil, false)
	var cells [][2]string
	for i, header := range rows[0][1:] {
		cells = append(cells, [2]string{header, rows[1][i+1]})
	}
	if outcome := write(cells...); outcome != imported {
		t.Fatalf("the file's own row came to %v", outcome)
	}
	assertWritten(models.StageReady, new(int64(1999)), &at, true)

	// As a person writes them, on Hanoi time.
	if outcome := write([2]string{"Stage", "DRAFT"}, [2]string{"Fee", "20.5"}, [2]string{"Published at", "2026-12-08 16:05"}, [2]string{"Featured", "off"}); outcome != imported {
		t.Fatalf("a person's row came to %v", outcome)
	}
	assertWritten(models.StageDraft, new(int64(2050)), new(at.AddDate(0, 0, 1)), false)
	if outcome := write([2]string{"Fee", "20.505"}); !strings.Contains(outcome.String(), "20.505") {
		t.Errorf("a fee of half a cent came to %v", outcome)
	}
}
