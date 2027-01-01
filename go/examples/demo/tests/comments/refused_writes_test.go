package comments

import (
	"context"
	"errors"
	"slices"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	dbschema "go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

const taken = "Another record already has these values"

// Its index has no rule, beforeCreate comes between a create's rules and its write, and the comments belong to one post.
func indexed(t *testing.T, beforeCreate func(context.Context) error) (*laraveltest.Client, []models.Comment) {
	t.Helper()
	policy := open[models.Comment]()
	policy.Restore, policy.ForceDelete = policy.Delete, policy.Delete
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	client := fixture(t, posts, panels.NewResource[models.Comment]().
		Policy(policy).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		BeforeCreate(beforeCreate).
		Form(func(c *models.Comment) *form.Form {
			return form.New(form.NewSelect(&c.PostID).Relationship(&c.Post, &c.Post.Title).Required(), form.NewTextInput(&c.AuthorName).Required().Unique(), form.NewTextInput(&c.AuthorEmail).Required())
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(table.NewTextInputColumn(&c.AuthorEmail)).Filters(table.NewTrashedFilter())
		}).
		RecordActions(action.NewDeleteAction(), action.NewRestoreAction()).
		ToolbarActions(action.NewDeleteBulkAction()))
	ctx := client.Context()
	comments, err := model.Query[models.Comment]().OrderBy("id").Limit(2).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[models.Comment]().WhereNotIn("id", []int64{comments[0].ID, comments[1].ID}).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	for i, name := range []string{"ada", "linus"} {
		if err := model.Update(ctx, &comments[i], db.Values{"author_name": name, "author_email": name + "@example.com"}); err != nil {
			t.Fatal(err)
		}
	}
	if err := dbschema.Alter(ctx, "comments", func(table *dbschema.Blueprint) {
		table.Unique("author_name")
		table.Unique("author_email")
	}); err != nil {
		t.Fatal(err)
	}

	return client, comments
}

func reader(post int64, name, email string) map[string]any {
	return map[string]any{"post_id": post, "author_name": name, "author_email": email}
}

func TestAWriteThatAnIndexRefusesSaysThatAnotherRecordHasTheValues(t *testing.T) {
	client, comments := indexed(t, func(context.Context) error { return nil })
	editor := tests.As(t, client, models.RoleEditor)
	list, linus := "/fixture/comments", "/fixture/comments/"+strconv.FormatInt(comments[1].ID, 10)
	refuses := func(name string, send func(browser *webtest.Client) *webtest.Response) {
		t.Helper()
		send(editor.From(list).WithoutRedirects()).AssertFound()
		halogentest.AssertNotified(t, editor.Get(list).AssertOK(), schema.StatusDanger, taken)
		if emails, err := model.Query[models.Comment]().OrderBy("id").Pluck[string](client.Context(), "author_email"); err != nil || !slices.Equal(emails, []string{"ada@example.com", "linus@example.com"}) {
			t.Errorf("after the refused %s, the comments are from %v, %v", name, emails, err)
		}
	}

	refuses("create", func(browser *webtest.Client) *webtest.Response {
		return browser.PostJSON(list, reader(comments[0].PostID, "grace", "ada@example.com"))
	})
	refuses("edit", func(browser *webtest.Client) *webtest.Response {
		return browser.WithHeader("If-Match", "*").PatchJSON(linus, reader(comments[0].PostID, "linus", "ada@example.com"))
	})
	refuses("cell", func(browser *webtest.Client) *webtest.Response {
		return browser.WithHeader("If-Match", "*").PatchJSON(linus+"/columns/author_email", map[string]any{"value": "ada@example.com"})
	})
}

// The index lets a comment have the email of one in the trash.
func indexedLive(t *testing.T) (*laraveltest.Client, []models.Comment) {
	t.Helper()
	client, comments := indexed(t, func(context.Context) error { return nil })
	ctx := client.Context()
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("MySQL has no index over a part of the rows")
	}
	if err := dbschema.Alter(ctx, "comments", func(table *dbschema.Blueprint) { table.DropUnique("comments_author_email_unique") }); err != nil {
		t.Fatal(err)
	}
	if _, err := db.Unprepared(ctx, "create unique index live_authors on comments (author_email) where deleted_at is null"); err != nil {
		t.Fatal(err)
	}

	return client, comments
}

func TestAnUndoGoesOnPastARestoreThatAnIndexRefuses(t *testing.T) {
	client, comments := indexedLive(t)
	admin := tests.As(t, client, models.RoleAdmin)
	list := "/fixture/comments"
	halogentest.CallBulkAction(admin.From(list).WithoutRedirects(), list, "delete", []any{strconv.FormatInt(comments[0].ID, 10), strconv.FormatInt(comments[1].ID, 10)}, nil).AssertFound()
	undo := halogentest.UndoURL(t, admin.Get(list).AssertOK())
	if err := model.Create(client.Context(), &models.Comment{PostID: comments[0].PostID, AuthorName: "grace", AuthorEmail: "ada@example.com", Body: "First"}); err != nil {
		t.Fatal(err)
	}

	admin.From(list).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, admin.Get(list).AssertOK(), schema.StatusWarning, "Undone")
	if ada, linus := isDeleted(client, comments[0].ID), isDeleted(client, comments[1].ID); !ada || linus {
		t.Errorf("the undo leaves ada's comment deleted: %v, and linus's: %v", ada, linus)
	}
}

func TestARestoreThatAnIndexRefusesLeavesTheRecordInTheTrash(t *testing.T) {
	client, comments := indexedLive(t)
	ctx := client.Context()
	if err := model.Update(ctx, &comments[1], db.Values{"author_email": "ada@example.com", "deleted_at": time.Now()}); err != nil {
		t.Fatal(err)
	}

	admin := tests.As(t, client, models.RoleAdmin)
	halogentest.CallAction(admin.From("/fixture/comments").WithoutRedirects(), "/fixture/comments/"+strconv.FormatInt(comments[1].ID, 10), "restore", nil).AssertFound()
	halogentest.AssertNotified(t, admin.Get("/fixture/comments").AssertOK(), schema.StatusDanger, taken)
	if !isDeleted(client, comments[1].ID) {
		t.Error("the refused restore took the comment out of the trash")
	}
}

func TestAWriteNamesTheFieldOfAValueThatAnotherSaveTookAfterItsRulesRan(t *testing.T) {
	var client *laraveltest.Client
	var comments []models.Comment
	client, comments = indexed(t, func(ctx context.Context) error {
		return model.Create(ctx, &models.Comment{PostID: comments[0].PostID, AuthorName: "grace", AuthorEmail: "grace@example.org", Body: "First"})
	})

	tests.As(t, client, models.RoleEditor).PostJSON("/fixture/comments", reader(comments[0].PostID, "grace", "grace@example.com")).
		AssertUnprocessable().AssertInvalid("author_name")
}

func TestAWriteReadsMariaDBsChangedRecordAsNoTakenValue(t *testing.T) {
	client, comments := indexed(t, func(context.Context) error {
		return &db.QueryError{Code: "1020", Failure: db.Deadlock, Err: errors.New("record has changed since last read")}
	})
	editor := tests.As(t, client, models.RoleEditor)

	editor.From("/fixture/comments").WithoutRedirects().PostJSON("/fixture/comments", reader(comments[0].PostID, "grace", "grace@example.com")).AssertFound()
	halogentest.AssertNotified(t, editor.Get("/fixture/comments").AssertOK(), schema.StatusDanger, "Something went wrong, so nothing was saved. Try again.")
}

func TestAWriteSaysThatAValueIsPastWhatItsColumnHolds(t *testing.T) {
	client, comments := indexed(t, func(context.Context) error {
		return &db.QueryError{Code: "22001", Err: errors.New("value too long")}
	})

	editor := tests.As(t, client, models.RoleEditor)
	editor.From("/fixture/comments").WithoutRedirects().PostJSON("/fixture/comments", reader(comments[0].PostID, "grace", "grace@example.com")).AssertFound()
	halogentest.AssertNotified(t, editor.Get("/fixture/comments").AssertOK(), schema.StatusDanger, "One of the values is too long or too large to save")
}
