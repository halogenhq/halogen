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
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// What the posts list asks the database for: a partial reload of the list,
// such as the bell's, the sidebar's badges' or the weekly chart's, runs only
// its own prop's queries, and reads none of the list's records.

// queryLog holds the SQL of the queries that The Forge runs, in lowercase
// with its identifiers unquoted, so that one assertion fits every engine.
type queryLog struct {
	mu  sync.Mutex
	sql []string
}

// listening returns a log of The Forge's queries and the option that keeps
// it, through the application's query listener.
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

// take returns the reads since the last take, but the two that open every
// request under The Forge: the title by its slug, and the user's place on
// its staff.
func (l *queryLog) take() []string {
	l.mu.Lock()
	defer l.mu.Unlock()
	taken := slices.DeleteFunc(l.sql, func(sql string) bool { return !strings.HasPrefix(sql, "select") || reads(sql, "publications") })
	l.sql = nil

	return taken
}

// assertRead asserts that the reads since the last take read tables, each
// table at least once, and no other table.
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

// names reports whether sql names table as a table of its own.
func reads(sql, table string) bool {
	return regexp.MustCompile(`(from|join) ` + regexp.QuoteMeta(table) + `\b`).MatchString(sql)
}

// postsList returns the log of The Forge's queries and the posts list as
// an editor sees it.
func postsList(t *testing.T) (*queryLog, *webtest.Response) {
	log, listen := listening()
	client := tests.New(t, listen)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	list := editor.Get("/admin/forge/posts").AssertOK()
	log.take()

	return log, list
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
