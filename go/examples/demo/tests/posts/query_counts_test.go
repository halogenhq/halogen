package posts

import (
	"context"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"demo/models"
	"demo/tests"
)

// What the posts list asks the database for, as Filament holds its tables'
// queries: a partial reload of the list, such as the bell's, the sidebar's
// badges', the tabs' or the weekly chart's, and a grouped, searched or sorted
// page run as many queries however many posts, comments or writers there are,
// a visit that carries the total spares the count, and a selection
// of every match reads the posts' keys alone.

// In lowercase with its identifiers unquoted, so that one check fits every engine.
type queryLog struct {
	mu  sync.Mutex
	sql []string
}

func listening() (*queryLog, laraveltest.Option) {
	log := &queryLog{}

	return log, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(_ context.Context, query db.ExecutedQuery) {
			sql := strings.ToLower(strings.NewReplacer(`"`, "", "`", "").Replace(query.SQL))
			log.mu.Lock()
			defer log.mu.Unlock()
			log.sql = append(log.sql, sql)
		}
	})
}

// It leaves out the reads that open every request: the title by its slug, the user's place on its staff, and the
// abilities that their roles hold.
func (l *queryLog) take() []string {
	l.mu.Lock()
	defer l.mu.Unlock()
	// PostgreSQL's and MySQL's unions open with a parenthesis.
	taken := slices.DeleteFunc(l.sql, func(sql string) bool {
		return !strings.HasPrefix(strings.TrimPrefix(sql, "("), "select") || reads(sql, "publications") ||
			reads(sql, "roles") || reads(sql, "permissions")
	})
	l.sql = nil

	return taken
}

// assertSameWithMorePosts checks that request runs as many queries once The
// Forge has more posts as it did before.
func (l *queryLog) assertSameWithMorePosts(t *testing.T, ctx context.Context, request func()) {
	t.Helper()
	l.take()
	request()
	few := l.take()
	morePosts(t, ctx, 3)
	l.take()
	request()
	if many := l.take(); len(many) != len(few) {
		t.Errorf("%d queries with more posts, and %d before: %q", len(many), len(few), many)
	}
}

// morePosts files count more posts at The Forge, each by a writer of its own
// and with a comment to review, so that a query run for each of them shows.
func morePosts(t *testing.T, ctx context.Context, count int) {
	t.Helper()
	forge := tests.Forge(t, ctx)
	for n := range count {
		writer := tests.Hire(t, ctx, models.RoleAuthor, fmt.Sprintf("writer.%d@forge.test", n))
		post := models.Post{
			PublicationID: forge.ID, UserID: writer.ID, Title: fmt.Sprintf("Filed by writer %d", n),
			Stage: models.StageReady, Published: true, PublishedAt: new(time.Now()),
		}
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
		comment := models.Comment{
			PostID: post.ID, AuthorName: "Quill Reader", AuthorEmail: "quill.reader@readers.test", Body: "Thanks.",
			Status: models.CommentStatusPending,
		}
		if err := model.Create(ctx, &comment); err != nil {
			t.Fatal(err)
		}
	}
}

func reads(sql, table string) bool {
	return regexp.MustCompile(`(from|join) ` + regexp.QuoteMeta(table) + `\b`).MatchString(sql)
}

func postsList(t *testing.T) (*queryLog, context.Context, *webtest.Response) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	list := editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	return log, client.Context(), list
}

func TestAVisitThatCarriesTheTotalCountsNothing(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	editor.Get("/admin/forge/posts?page=2").AssertOK().AssertProp("records.total", 60)
	counted := log.take()
	editor.Get("/admin/forge/posts?page=2&total=60").AssertOK().AssertProp("records.total", 60)
	if carried := log.take(); len(carried) >= len(counted) {
		t.Errorf("the page ran %d queries with the total, and %d without: %q", len(carried), len(counted), carried)
	}
}

func TestTheBellCountsWithTheSameQueriesHoweverManyPosts(t *testing.T) {
	log, ctx, list := postsList(t)
	list.ReloadOnly("unreadDatabaseNotificationsCount").AssertProp("unreadDatabaseNotificationsCount", 0)
	log.assertSameWithMorePosts(t, ctx, func() {
		list.ReloadOnly("unreadDatabaseNotificationsCount").AssertOK()
	})
}

func TestTheBadgesCountWithTheSameQueriesHoweverManyPosts(t *testing.T) {
	log, ctx, list := postsList(t)
	list.ReloadOnly("navigationBadges").AssertProp("navigationBadges./admin/forge/comments.label", "40")
	log.assertSameWithMorePosts(t, ctx, func() {
		list.ReloadOnly("navigationBadges").AssertInertiaMatches(func(props *webtest.JSON) { props.Has("navigationBadges").Etc() })
	})
}

func TestTheWeeklyChartCountsWithTheSameQueriesHoweverManyPosts(t *testing.T) {
	log, ctx, list := postsList(t)
	log.assertSameWithMorePosts(t, ctx, func() {
		list.ReloadOnly("widget:posts-per-week").AssertInertiaMatches(func(props *webtest.JSON) { props.Has("widget:posts-per-week").Etc() })
	})
}

func TestTheTabsBadgesCountWithTheSameQueriesHoweverManyPosts(t *testing.T) {
	log, ctx, list := postsList(t)
	log.assertSameWithMorePosts(t, ctx, func() {
		list.ReloadOnly("tabCounts").AssertInertiaMatches(func(props *webtest.JSON) {
			props.Has("tabCounts.all").Has("tabCounts.needs_review").Has("tabCounts.scheduled").Etc()
		})
	})
}

func TestTheGroupsOfAPageAreSummedWithTheSameQueriesHoweverManyItShows(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	admin := tests.As(t, client, models.RoleAdmin)
	admin.Get("/admin/forge/posts").AssertOK()
	log.take()

	groups := func(page string) []string {
		admin.Get("/admin/forge/posts?group=stage&per_page=" + page).AssertOK().
			AssertInertiaMatches(func(props *webtest.JSON) { props.Has("groups").Etc() })
		return log.take()
	}
	if few, many := groups("5"), groups("50"); len(few) != len(many) {
		t.Errorf("a page of 5 posts in groups ran %d queries, and one of 50 %d: %q", len(few), len(many), many)
	}
}

// With the page's summaries, which sum its fees by its keys.
func TestASearchedPageLooksItsAuthorsUpWithTheSameQueriesHoweverManyPostsItHolds(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	admin := tests.As(t, client, models.RoleAdmin)
	admin.Get("/admin/forge/posts").AssertOK()
	log.take()

	authors := func(page string) []string {
		admin.Get("/admin/forge/posts?search=practice&per_page=" + page).AssertOK().
			AssertInertiaMatches(func(props *webtest.JSON) { props.Has("pageSummaries.fee").Etc() })
		return slices.DeleteFunc(log.take(), func(sql string) bool { return !reads(sql, "users") })
	}
	if few, many := authors("1"), authors("5"); len(few) != len(many) {
		t.Errorf("a searched page of 1 post looked its authors up %d times, and one of 5 %d times: %q", len(few), len(many), many)
	}
}

func TestTheAuthorsAreLinkedWithTheSameQueriesHoweverManyPostsThePageHolds(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	authors := func(page string) []string {
		editor.Get("/admin/forge/posts?sort=id&per_page="+page).AssertOK().
			AssertProp("records.data.0.$cells.user__name.url", "http://example.com/admin/forge/staff/3/edit")
		return slices.DeleteFunc(log.take(), func(sql string) bool { return !reads(sql, "users") })
	}
	if few, many := authors("10"), authors("50"); len(few) != len(many) {
		t.Errorf("a page of 10 posts reads the staff %d times, and one of 50 %d times: %q", len(few), len(many), many)
	}
}

// The authors join the posts' keys, whatever the title holds, and the page's posts are then read by their keys.
func TestASortByTheAuthorJoinsTheAuthorsWithTheSameQueriesHoweverManyPostsThePageHolds(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	sorted := func(page string) []string {
		editor.Get("/admin/forge/posts" + page).AssertOK()
		queries := log.take()
		joins := slices.DeleteFunc(slices.Clone(queries), func(sql string) bool {
			return !strings.Contains(sql, "left join (select halogen_related.id as halogen_related_key")
		})
		if len(joins) == 0 || slices.ContainsFunc(joins, func(sql string) bool { return !strings.HasPrefix(sql, "select posts.id from posts") }) {
			t.Errorf("%s reads the keys of its page through %q", page, joins)
		}

		return queries
	}
	few, many := sorted("?per_page=10&sort=user__name"), sorted("?per_page=50&sort=-user__name")
	if len(few) != len(many) {
		t.Errorf("a sorted page of 10 posts ran %d queries, and one of 50 %d: %q", len(few), len(many), many)
	}
	sorted("?per_page=50&sort=-user__name&page=2")
}

func TestASelectionOfEveryMatchReadsThePostsKeysAlone(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	editor.WithoutRedirects().From("/admin/forge/posts").
		PostJSON("/admin/forge/posts/bulk-actions/delete", map[string]any{"all": true, "except": []string{"1"}, "input": map[string]any{}}).
		AssertRedirect("/admin/forge/posts")
	selected := slices.DeleteFunc(log.take(), func(sql string) bool { return !reads(sql, "posts") || !strings.Contains(sql, "order by") })
	if len(selected) == 0 || slices.ContainsFunc(selected, func(sql string) bool { return !strings.HasPrefix(sql, "select posts.id from posts") }) {
		t.Errorf("the selection reads its keys through %q", selected)
	}
	forge := func() *model.Builder[models.Post] {
		return model.Query[models.Post]().WhereRelation("publication", "slug", "=", "forge")
	}
	// The policy keeps a published post.
	kept, err := forge().WhereEq("published", true).Pluck[int64](client.Context(), "id")
	if err != nil {
		t.Fatal(err)
	}
	kept = append(kept, 1)
	slices.Sort(kept)
	left, err := forge().Pluck[int64](client.Context(), "id")
	slices.Sort(left)
	if err != nil || !slices.Equal(left, slices.Compact(kept)) {
		t.Errorf("the posts %v are left, %v, not the published ones and the one kept out of the selection", left, err)
	}
}
