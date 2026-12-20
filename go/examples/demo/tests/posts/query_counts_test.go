package posts

import (
	"context"
	"regexp"
	"slices"
	"strings"
	"sync"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"demo/models"
	"demo/tests"
)

// What the posts list asks the database for: a partial reload of the list,
// such as the bell's, the sidebar's badges' or the weekly chart's, runs only
// its own prop's queries, and reads none of the list's records.

// In lowercase with its identifiers unquoted, so that one assertion fits every engine.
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

func (l *queryLog) assertRead(t *testing.T, tables ...string) {
	t.Helper()
	queries := l.take()
	for _, table := range tables {
		if !slices.ContainsFunc(queries, func(sql string) bool { return reads(sql, table) }) {
			t.Errorf("no query reads %s: %q", table, queries)
		}
	}
	for _, sql := range queries {
		if !slices.ContainsFunc(tables, func(table string) bool { return reads(sql, table) }) {
			t.Errorf("a query reads past %v: %s", tables, sql)
		}
	}
}

func reads(sql, table string) bool {
	return regexp.MustCompile(`(from|join) ` + regexp.QuoteMeta(table) + `\b`).MatchString(sql)
}

func postsList(t *testing.T) (*queryLog, *webtest.Response) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	list := editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	return log, list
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
	if carried := log.take(); len(carried) != len(counted)-1 {
		t.Errorf("the page ran %d queries with the total, and %d without: %q", len(carried), len(counted), carried)
	}
}

func TestTheBellCountsOnlyTheUnreadNotifications(t *testing.T) {
	log, list := postsList(t)
	list.ReloadOnly("unreadDatabaseNotificationsCount").AssertProp("unreadDatabaseNotificationsCount", 0)
	log.assertRead(t, "notifications")
}

func TestTheBadgesCountOnlyWhatTheyShow(t *testing.T) {
	log, list := postsList(t)
	list.ReloadOnly("navigationBadges").AssertInertiaMatches(func(props *webtest.JSON) { props.Has("navigationBadges").Etc() }).
		AssertProp("navigationBadges./admin/forge/comments.label", "40")
	// The calendar counts this week's meetups and the queue counts pending comments under this title's posts.
	log.assertRead(t, "meetups", "comments", "posts")
}

func TestTheWeeklyChartCountsOnlyItsPosts(t *testing.T) {
	log, list := postsList(t)
	list.ReloadOnly("widget:posts-per-week").AssertInertiaMatches(func(props *webtest.JSON) { props.Has("widget:posts-per-week").Etc() })
	// The chart stacks its weeks by section, so it reads the sections, and
	// then their posts.
	log.assertRead(t, "categories", "posts")
}

func TestTheTabsBadgesAreCountedInOneQuery(t *testing.T) {
	log, list := postsList(t)
	list.ReloadOnly("tabCounts").AssertInertiaMatches(func(props *webtest.JSON) {
		props.Has("tabCounts.needs_review").Has("tabCounts.scheduled").Etc()
	})
	if counted := log.take(); len(counted) != 1 {
		t.Errorf("the two tabs' badges ran %d queries: %q", len(counted), counted)
	}
}

func TestTheGroupsOfAPageAreSummedInOneQuery(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	admin := tests.As(t, client, models.RoleAdmin)
	admin.Get("/admin/forge/posts").AssertOK()
	log.take()

	admin.Get("/admin/forge/posts?per_page=50").AssertOK().AssertProp("groups", nil)
	plain := log.take()
	admin.Get("/admin/forge/posts?per_page=50&group=stage").AssertOK().AssertProp("groups.2.key", "in_review")
	if grouped := log.take(); len(grouped) != len(plain)+1 {
		t.Errorf("the grouped page ran %d queries, and %d without groups: %q", len(grouped), len(plain), grouped)
	}
}

// The page's fees are summed by the page's keys, which the search found once for the count and the page.
func TestASearchedPageLooksItsAuthorsUpOnce(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	admin := tests.As(t, client, models.RoleAdmin)
	admin.Get("/admin/forge/posts").AssertOK()
	log.take()

	admin.Get("/admin/forge/posts?search=practice&per_page=5").AssertOK().
		AssertInertiaMatches(func(props *webtest.JSON) { props.Has("pageSummaries.fee").Etc() })
	authors := slices.DeleteFunc(log.take(), func(sql string) bool { return !reads(sql, "users") || !strings.Contains(sql, "like") })
	if len(authors) != 1 {
		t.Errorf("the searched page looked its authors up %d times: %q", len(authors), authors)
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
			AssertProp("records.data.0.$cells.user__name.url", "http://example.com/admin/forge/staff/3")
		return slices.DeleteFunc(log.take(), func(sql string) bool { return !reads(sql, "users") })
	}
	if few, many := authors("10"), authors("50"); len(few) != len(many) {
		t.Errorf("a page of 10 posts reads the staff %d times, and one of 50 %d times: %q", len(few), len(many), many)
	}
}

// The authors join the posts once, whatever the title holds, and the page's posts are then read by their keys.
func TestASortByTheAuthorJoinsTheAuthors(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	editor.Get("/admin/forge/posts?per_page=50").AssertOK()
	plain := log.take()
	for _, page := range []string{"?per_page=50&sort=user__name", "?per_page=50&sort=-user__name&page=2"} {
		editor.Get("/admin/forge/posts" + page).AssertOK()
		sorted := log.take()
		if len(sorted) > len(plain)+1 {
			t.Errorf("%s ran %d queries, and the list by its default sort %d: %q", page, len(sorted), len(plain), sorted)
		}
		joins := slices.DeleteFunc(slices.Clone(sorted), func(sql string) bool { return !strings.Contains(sql, "left join (select id as halogen_related_key") })
		if len(joins) != 1 || !strings.HasPrefix(joins[0], "select posts.id from posts") {
			t.Errorf("%s reads the keys of its page through %q", page, joins)
		}
	}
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
	if len(selected) != 1 || !strings.HasPrefix(selected[0], "select posts.id from posts") {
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
